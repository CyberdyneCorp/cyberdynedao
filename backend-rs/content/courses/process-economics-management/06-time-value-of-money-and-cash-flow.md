# Time value of money and cash flow

A dollar today is worth more than a dollar next year - you could invest
today's dollar and earn a return, and inflation erodes the future one.
This is the **time value of money**, and it is the reason we cannot simply
add up a project's cash flows across years and compare the total.

Two mirror operations, both using a **discount rate** i (the return the
company requires, often the weighted average cost of capital):

- **Compounding** grows a present value forward: a value P grows to
  **F = P (1 + i)^n** after n years.
- **Discounting** brings a future value back: **PV = F / (1 + i)^n**. The
  factor **1 / (1 + i)^n** is the discount factor; it shrinks with time.

A project is a stream of **cash flows** over its life: a large negative
outflow while you build (CAPEX), then annual net inflows (revenue minus
OPEX minus tax) once it runs, spread over the plant life. Discounting each
year's cash flow to today lets you add them on a common basis.

Discounting a cash flow, worked:

```text
Discount rate i = 10 percent (0.10). Discount factor DF = 1/(1+i)^n

  Year n   Cash flow (MUSD)   DF = 1/1.1^n   Present value (MUSD)
    0        -70.0            1.000           -70.00
    1        +18.0            0.909           +16.36
    2        +18.0            0.826           +14.88
    3        +18.0            0.751           +13.52
    4        +18.0            0.683           +12.29
    5        +18.0            0.621           +11.18
  ---------------------------------------------------------------
  Sum of discounted inflows (yr 1-5)          +68.23
  Net (add year 0 outflow)                     -1.77  -> NPV
```

```mermaid
graph LR
    NOW["Cash flow at year n"] --> DF["Divide by one plus i to the n"]
    DF --> PV["Present value today"]
    PV --> SUM["Sum all years"]
    SUM --> BASIS["Common basis for comparison"]
    RATE["Discount rate i is required return"] --> DF
```

Remember: money has a time value, so discount every future cash flow to
today before you add or compare - the discount rate carries the required
return.
