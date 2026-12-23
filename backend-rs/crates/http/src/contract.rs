//! Request validation driven by the published OpenAPI document.
//!
//! The document is the one FastAPI generated, so constraints live in one place and invalid
//! requests get the same 422 body as before. `tests/contract.rs` replays recorded cases for
//! every operation.

use std::collections::HashMap;
use std::sync::LazyLock;

use regex::Regex;
use serde::Serialize;
use serde_json::{Map, Value, json};
use speedate::{Date, DateTime, DateTimeConfig, MicrosecondsPrecisionOverflowBehavior, ParseError};
use strum::EnumMessage;
use uuid::Uuid;

pub const OPENAPI: &str = include_str!("../contract/openapi.json");

pub static CONTRACT: LazyLock<Contract> = LazyLock::new(|| {
    let document = serde_json::from_str(OPENAPI).expect("the embedded OpenAPI document is JSON");
    Contract::new(document)
});

/// One entry of a 422 body.
#[derive(Debug, Serialize, PartialEq)]
pub struct FieldError {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub loc: Vec<Value>,
    pub msg: String,
    pub input: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ctx: Option<Value>,
}

struct Parameter {
    name: String,
    required: bool,
    schema: Value,
}

struct Body {
    required: bool,
    schema: Value,
}

#[derive(Default)]
pub struct Operation {
    path: Vec<Parameter>,
    query: Vec<Parameter>,
    json: Option<Body>,
}

pub struct Contract {
    operations: HashMap<(String, String), Operation>,
    schemas: Map<String, Value>,
}

impl Contract {
    fn new(mut document: Value) -> Self {
        let schemas = match document["components"]["schemas"].take() {
            Value::Object(schemas) => schemas,
            _ => Map::new(),
        };
        let mut operations = HashMap::new();
        for (path, methods) in document["paths"].as_object().into_iter().flatten() {
            for (method, operation) in methods.as_object().into_iter().flatten() {
                operations.insert(
                    (method.to_uppercase(), path.clone()),
                    Operation::new(operation),
                );
            }
        }
        Self {
            operations,
            schemas,
        }
    }

    /// `path` is the route template, such as `/api/v1/concepts/{slug}`.
    pub fn operation(&self, method: &str, path: &str) -> Option<&Operation> {
        self.operations.get(&(method.to_owned(), path.to_owned()))
    }

    pub fn operations(&self) -> impl Iterator<Item = (&str, &str)> {
        self.operations
            .keys()
            .map(|(method, path)| (method.as_str(), path.as_str()))
    }

    pub fn path(
        &self,
        operation: &Operation,
        sent: &[(String, String)],
        errors: &mut Vec<FieldError>,
    ) -> Value {
        self.parameters(&operation.path, "path", sent, errors)
    }

    pub fn query(
        &self,
        operation: &Operation,
        sent: &[(String, String)],
        errors: &mut Vec<FieldError>,
    ) -> Value {
        self.parameters(&operation.query, "query", sent, errors)
    }

    /// Validates a parsed body; `Null` means none was sent.
    pub fn body(&self, operation: &Operation, sent: &Value, errors: &mut Vec<FieldError>) -> Value {
        let Some(body) = &operation.json else {
            return Value::Null;
        };
        if sent.is_null() {
            if body.required {
                errors.push(missing(vec!["body".into()], &Value::Null));
            }
            return Value::Null;
        }
        Validator {
            schemas: &self.schemas,
            errors,
            loc: vec!["body".into()],
        }
        .check(&body.schema, sent)
    }

    fn parameters(
        &self,
        expected: &[Parameter],
        source: &str,
        sent: &[(String, String)],
        errors: &mut Vec<FieldError>,
    ) -> Value {
        let mut out = Map::new();
        for parameter in expected {
            let loc = vec![source.into(), parameter.name.as_str().into()];
            // The last of repeated values wins.
            let value = sent.iter().rev().find(|(name, _)| *name == parameter.name);
            if let Some((_, value)) = value {
                let value = Value::String(value.clone());
                let checked = Validator {
                    schemas: &self.schemas,
                    errors,
                    loc,
                }
                .check(&parameter.schema, &value);
                out.insert(parameter.name.clone(), checked);
            } else if parameter.required {
                errors.push(missing(loc, &Value::Null));
            }
        }
        Value::Object(out)
    }
}

impl Operation {
    fn new(operation: &Value) -> Self {
        let mut parsed = Self::default();
        for parameter in operation["parameters"].as_array().into_iter().flatten() {
            let list = match parameter["in"].as_str() {
                Some("path") => &mut parsed.path,
                Some("query") => &mut parsed.query,
                _ => continue,
            };
            list.push(Parameter {
                name: parameter["name"].as_str().unwrap_or_default().to_owned(),
                required: parameter["required"] == true,
                schema: parameter["schema"].clone(),
            });
        }
        let body = &operation["requestBody"];
        if let Some(json) = body["content"].get("application/json") {
            let required = body["required"] == true;
            parsed.json = Some(Body {
                required,
                schema: json["schema"].clone(),
            });
        }
        parsed
    }
}

pub(crate) fn missing(loc: Vec<Value>, input: &Value) -> FieldError {
    let msg = "Field required".to_owned();
    FieldError {
        kind: "missing",
        loc,
        msg,
        input: input.clone(),
        ctx: None,
    }
}

/// Walks a schema and a value together, collecting errors and returning the coerced value.
struct Validator<'a> {
    schemas: &'a Map<String, Value>,
    errors: &'a mut Vec<FieldError>,
    loc: Vec<Value>,
}

impl Validator<'_> {
    fn check(&mut self, schema: &Value, input: &Value) -> Value {
        if let Some(name) = schema["$ref"].as_str().and_then(|r| r.rsplit('/').next()) {
            let schemas = self.schemas;
            let target = &schemas[name];
            if target.get("enum").is_some() {
                return self.choice("enum", target, input);
            }
            return self.check(target, input);
        }
        if let Some(options) = schema["anyOf"].as_array() {
            // Every union in the contract is "this type, or null".
            return if input.is_null() {
                Value::Null
            } else {
                self.check(&options[0], input)
            };
        }
        if schema.get("enum").is_some() || schema.get("const").is_some() {
            return self.choice("literal_error", schema, input);
        }
        match schema["type"].as_str() {
            Some("string") => self.string(schema, input),
            Some("integer") => self.integer(schema, input),
            Some("boolean") => self.boolean(input),
            Some("array") => self.array(schema, input),
            Some("object") if schema.get("properties").is_some() => self.model(schema, input),
            Some("object") => self.dictionary(schema, input),
            _ => input.clone(),
        }
    }

    fn fail(&mut self, kind: &'static str, msg: impl Into<String>, input: &Value) -> Value {
        self.fail_with(kind, msg, input, None)
    }

    fn fail_with(
        &mut self,
        kind: &'static str,
        msg: impl Into<String>,
        input: &Value,
        ctx: Option<Value>,
    ) -> Value {
        let (loc, input) = (self.loc.clone(), input.clone());
        self.errors.push(FieldError {
            kind,
            loc,
            msg: msg.into(),
            input,
            ctx,
        });
        Value::Null
    }

    fn nested(&mut self, step: impl Into<Value>, schema: &Value, input: &Value) -> Value {
        self.loc.push(step.into());
        let value = self.check(schema, input);
        self.loc.pop();
        value
    }

    fn choice(&mut self, kind: &'static str, schema: &Value, input: &Value) -> Value {
        let single = schema.get("const").cloned().map(|only| vec![only]);
        let choices = single
            .or_else(|| schema["enum"].as_array().cloned())
            .unwrap_or_default();
        if choices.contains(input) {
            return input.clone();
        }
        let quoted: Vec<String> = choices
            .iter()
            .filter_map(Value::as_str)
            .map(|choice| format!("'{choice}'"))
            .collect();
        let expected = match quoted.split_last() {
            Some((last, rest)) if !rest.is_empty() => format!("{} or {last}", rest.join(", ")),
            _ => quoted.concat(),
        };
        let ctx = json!({ "expected": expected });
        self.fail_with(
            kind,
            format!("Input should be {expected}"),
            input,
            Some(ctx),
        )
    }

    fn string(&mut self, schema: &Value, input: &Value) -> Value {
        match schema["format"].as_str() {
            Some("uuid") => return self.uuid(input),
            Some("date-time") => return self.date_time(input),
            _ => {}
        }
        let Some(text) = input.as_str() else {
            return self.fail("string_type", "Input should be a valid string", input);
        };
        let length = text.chars().count() as u64;
        if let Some(max) = schema["maxLength"].as_u64().filter(|max| length > *max) {
            let msg = format!("String should have at most {max} character{}", plural(max));
            let ctx = json!({ "max_length": max });
            return self.fail_with("string_too_long", msg, input, Some(ctx));
        }
        if let Some(min) = schema["minLength"].as_u64().filter(|min| length < *min) {
            let msg = format!("String should have at least {min} character{}", plural(min));
            let ctx = json!({ "min_length": min });
            return self.fail_with("string_too_short", msg, input, Some(ctx));
        }
        if let Some(pattern) = schema["pattern"].as_str()
            && !Regex::new(pattern).is_ok_and(|regex| regex.is_match(text))
        {
            let msg = format!("String should match pattern '{pattern}'");
            let ctx = json!({ "pattern": pattern });
            return self.fail_with("string_pattern_mismatch", msg, input, Some(ctx));
        }
        input.clone()
    }

    fn uuid(&mut self, input: &Value) -> Value {
        let Some(text) = input.as_str() else {
            let msg = "UUID input should be a string, bytes or UUID object";
            return self.fail("uuid_type", msg, input);
        };
        match Uuid::parse_str(text) {
            Ok(id) => id.to_string().into(),
            Err(_) => {
                let reason = uuid_problem(text);
                let msg = format!("Input should be a valid UUID, {reason}");
                let ctx = json!({ "error": reason });
                self.fail_with("uuid_parsing", msg, input, Some(ctx))
            }
        }
    }

    /// Accepts what pydantic does (dates, a space separator, Unix times) and returns RFC 3339.
    /// A time without an offset is taken as UTC.
    fn date_time(&mut self, input: &Value) -> Value {
        let parsed = match input {
            Value::String(text) => parse_date_time(text).or_else(|_| {
                let date = Date::parse_bytes(text.as_bytes())?;
                DateTime::parse_str(&format!("{date}T00:00:00"))
            }),
            Value::Number(number) => {
                let seconds = number.as_f64().unwrap_or_default();
                let micros = ((seconds - seconds.floor()) * 1e6).round() as u32;
                DateTime::from_timestamp(seconds.floor() as i64, micros)
            }
            _ => return self.fail("datetime_type", "Input should be a valid datetime", input),
        };
        match parsed {
            Ok(value) if value.time.tz_offset.is_none() => format!("{value}Z").into(),
            Ok(value) => value.to_string().into(),
            Err(error) => {
                let reason = error.get_documentation().unwrap_or("invalid value");
                let msg = format!("Input should be a valid datetime or date, {reason}");
                let ctx = json!({ "error": reason });
                self.fail_with("datetime_from_date_parsing", msg, input, Some(ctx))
            }
        }
    }

    fn integer(&mut self, schema: &Value, input: &Value) -> Value {
        let number = match input {
            Value::Bool(flag) => Some(i64::from(*flag)),
            Value::Number(number) => match (number.as_i64(), number.as_f64()) {
                (Some(number), _) => Some(number),
                (None, Some(float)) if float.fract() != 0.0 => {
                    let msg =
                        "Input should be a valid integer, got a number with a fractional part";
                    return self.fail("int_from_float", msg, input);
                }
                (None, float) => float.filter(|f| f.abs() < 9.2e18).map(|f| f as i64),
            },
            Value::String(text) => match parse_integer(text) {
                Some(number) => number,
                None => {
                    let msg =
                        "Input should be a valid integer, unable to parse string as an integer";
                    return self.fail("int_parsing", msg, input);
                }
            },
            _ => return self.fail("int_type", "Input should be a valid integer", input),
        };
        let Some(number) = number else {
            let msg = "Unable to parse input string as an integer, exceeded maximum size";
            return self.fail("int_parsing_size", msg, input);
        };
        if let Some(max) = bound(schema, "maximum").filter(|max| number > *max) {
            let msg = format!("Input should be less than or equal to {max}");
            return self.fail_with("less_than_equal", msg, input, Some(json!({ "le": max })));
        }
        if let Some(min) = bound(schema, "minimum").filter(|min| number < *min) {
            let msg = format!("Input should be greater than or equal to {min}");
            return self.fail_with("greater_than_equal", msg, input, Some(json!({ "ge": min })));
        }
        number.into()
    }

    fn boolean(&mut self, input: &Value) -> Value {
        let parsed = match input {
            Value::Bool(flag) => Some(*flag),
            Value::Number(number) => match number.as_f64() {
                Some(1.0) => Some(true),
                Some(0.0) => Some(false),
                Some(other) if other.fract() != 0.0 => {
                    return self.fail("bool_type", "Input should be a valid boolean", input);
                }
                _ => None,
            },
            Value::String(text) => match text.to_ascii_lowercase().as_str() {
                "1" | "on" | "t" | "true" | "y" | "yes" => Some(true),
                "0" | "off" | "f" | "false" | "n" | "no" => Some(false),
                _ => None,
            },
            _ => return self.fail("bool_type", "Input should be a valid boolean", input),
        };
        match parsed {
            Some(flag) => flag.into(),
            None => {
                let msg = "Input should be a valid boolean, unable to interpret input";
                self.fail("bool_parsing", msg, input)
            }
        }
    }

    fn array(&mut self, schema: &Value, input: &Value) -> Value {
        let Some(items) = input.as_array() else {
            return self.fail("list_type", "Input should be a valid list", input);
        };
        let length = items.len() as u64;
        if let Some(max) = schema["maxItems"].as_u64().filter(|max| length > *max) {
            return self.wrong_length("too_long", "most", "max_length", max, input);
        }
        let before = self.errors.len();
        let checked = items
            .iter()
            .enumerate()
            .map(|(index, item)| self.nested(index, &schema["items"], item))
            .collect();
        // The minimum counts valid items, so it is not reported on top of item errors.
        if self.errors.len() == before
            && let Some(min) = schema["minItems"].as_u64().filter(|min| length < *min)
        {
            return self.wrong_length("too_short", "least", "min_length", min, input);
        }
        Value::Array(checked)
    }

    fn wrong_length(
        &mut self,
        kind: &'static str,
        bound: &str,
        key: &str,
        limit: u64,
        input: &Value,
    ) -> Value {
        let actual = input.as_array().map_or(0, Vec::len);
        let msg = format!(
            "List should have at {bound} {limit} item{} after validation, not {actual}",
            plural(limit)
        );
        let ctx = json!({ "field_type": "List", key: limit, "actual_length": actual });
        self.fail_with(kind, msg, input, Some(ctx))
    }

    fn dictionary(&mut self, schema: &Value, input: &Value) -> Value {
        let Some(entries) = input.as_object() else {
            return self.fail("dict_type", "Input should be a valid dictionary", input);
        };
        let mut out = Map::new();
        for (key, value) in entries {
            self.loc.push(key.as_str().into());
            let mut checked_key = Value::String(key.clone());
            if let Some(names) = schema.get("propertyNames") {
                let names = json!({ "type": "string", "format": names["format"] });
                checked_key = self.nested("[key]", &names, &checked_key);
            }
            let checked = match &schema["additionalProperties"] {
                Value::Object(_) => self.check(&schema["additionalProperties"], value),
                _ => value.clone(),
            };
            self.loc.pop();
            out.insert(checked_key.as_str().unwrap_or(key).to_owned(), checked);
        }
        Value::Object(out)
    }

    /// Fields may be sent under their camelCase name or its snake_case form. Absent fields stay
    /// absent, so handlers can tell them from an explicit null.
    fn model(&mut self, schema: &Value, input: &Value) -> Value {
        let Some(sent) = input.as_object() else {
            let msg = "Input should be a valid dictionary or object to extract fields from";
            return self.fail("model_attributes_type", msg, input);
        };
        let required: Vec<&str> = schema["required"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        let mut out = Map::new();
        let mut known = Vec::new();
        for (name, field) in schema["properties"].as_object().into_iter().flatten() {
            let snake = snake_case(name);
            let given = sent
                .get_key_value(name)
                .or_else(|| sent.get_key_value(&snake));
            if let Some((given_name, value)) = given {
                // Errors name the field as the client did.
                let checked = self.nested(given_name.as_str(), field, value);
                out.insert(name.clone(), checked);
            } else if required.contains(&name.as_str()) {
                let mut loc = self.loc.clone();
                loc.push(name.as_str().into());
                self.errors.push(missing(loc, input));
            }
            known.extend([name.clone(), snake]);
        }
        if schema["additionalProperties"] == false {
            for (name, value) in sent.iter().filter(|(name, _)| !known.contains(name)) {
                self.loc.push(name.as_str().into());
                self.fail("extra_forbidden", "Extra inputs are not permitted", value);
                self.loc.pop();
            }
        }
        Value::Object(out)
    }
}

/// Integer bounds are written as floats: `100.0`.
fn bound(schema: &Value, name: &str) -> Option<i64> {
    schema[name].as_f64().map(|limit| limit as i64)
}

fn plural(count: u64) -> &'static str {
    if count == 1 { "" } else { "s" }
}

/// Digits past the microseconds are dropped, not refused.
fn parse_date_time(text: &str) -> Result<DateTime, ParseError> {
    let mut config = DateTimeConfig::default();
    config.time_config.microseconds_precision_overflow_behavior =
        MicrosecondsPrecisionOverflowBehavior::Truncate;
    DateTime::parse_bytes_with_config(text.as_bytes(), &config)
}

/// `None`: not an integer. `Some(None)`: an integer too large to hold.
fn parse_integer(text: &str) -> Option<Option<i64>> {
    let text = text.trim();
    let whole = match text.split_once('.') {
        Some((whole, zeros)) if zeros.bytes().all(|digit| digit == b'0') => whole,
        Some(_) => return None,
        None => text,
    };
    let digits = whole.strip_prefix(['+', '-']).unwrap_or(whole);
    let groups_are_digits = digits
        .split('_')
        .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()));
    groups_are_digits.then(|| whole.replace('_', "").parse().ok())
}

fn snake_case(name: &str) -> String {
    let mut out = String::with_capacity(name.len() + 4);
    for letter in name.chars() {
        if letter.is_ascii_uppercase() {
            out.push('_');
        }
        out.push(letter.to_ascii_lowercase());
    }
    out
}

/// Why a text is not a UUID, in the words clients already receive. The `uuid` crate changes its
/// wording between releases.
fn uuid_problem(text: &str) -> String {
    let bad = |(_, letter): &(usize, char)| !letter.is_ascii_hexdigit() && *letter != '-';
    if let Some((index, letter)) = text.char_indices().find(bad) {
        return format!("invalid character: found `{letter}` at {}", index + 1);
    }
    let groups: Vec<usize> = text.split('-').map(str::len).collect();
    match groups.as_slice() {
        [length] => {
            format!("invalid length: expected length 32 for simple format, found {length}")
        }
        [_, _, _, _, _] => groups
            .iter()
            .zip([8, 4, 4, 4, 12])
            .enumerate()
            .find(|(_, (found, expected))| *found != expected)
            .map(|(index, (found, expected))| {
                format!("invalid group length in group {index}: expected {expected}, found {found}")
            })
            .unwrap_or_default(),
        _ => format!("invalid group count: expected 5, found {}", groups.len()),
    }
}
