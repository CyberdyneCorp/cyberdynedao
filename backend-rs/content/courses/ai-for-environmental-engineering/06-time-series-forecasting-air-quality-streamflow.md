# Time-series forecasting (air quality, streamflow)

Much environmental data is a **time series** - values ordered in time,
where each point depends on the ones before. Forecasting the next value
(tomorrow's PM2.5, next week's river flow) is its own discipline, and the
first rule breaks a habit from ordinary ML: **you must never shuffle time**.

Because past predicts future, you validate with a **forward chaining**
split - train on earlier data, test on strictly later data. A random
train/test split leaks the future into the past and gives fantasy scores.

The methods span a ladder:

- **Classical statistics** - ARIMA and SARIMA capture trend and
  seasonality; excellent, interpretable baselines for a single series.
- **Machine learning on lag features** - turn the series into a table of
  lagged values and let gradient boosting learn; strong and practical.
- **Deep learning** - LSTM and other recurrent networks, or Transformers,
  for long, complex, multi-variable sequences (weather-driven streamflow).

Environmental series have structure you should exploit as **features**:

```text
Useful engineered features for an air-quality forecast:
  lag_1h, lag_24h        -> yesterday and same-hour-yesterday values
  roll_mean_24h          -> smoothed recent level
  hour, day_of_week      -> daily and weekly traffic cycles
  temp, wind_speed, rain -> meteorology drives dispersion
  is_holiday             -> emissions differ on holidays
```

A minimal forward-chaining setup with scikit-learn:

```python
from sklearn.model_selection import TimeSeriesSplit
from sklearn.ensemble import GradientBoostingRegressor

tscv = TimeSeriesSplit(n_splits=5)      # each fold trains on the past only
for train_idx, test_idx in tscv.split(X):
    model = GradientBoostingRegressor().fit(X.iloc[train_idx], y.iloc[train_idx])
    score = model.score(X.iloc[test_idx], y.iloc[test_idx])
```

Always report the forecast with a **horizon** (how far ahead) and an
**uncertainty band** - a single number without "how far and how sure" is
not an actionable forecast for a health advisory or a flood warning.

```mermaid
graph LR
    SERIES["Raw time series"] --> LAGS["Build lag and calendar features"]
    LAGS --> MET["Add meteorology drivers"]
    MET --> SPLIT["Forward chaining split"]
    SPLIT --> FIT["Train on past"]
    FIT --> FCAST["Forecast next horizon"]
    FCAST --> BAND["Report with uncertainty band"]
```

Remember: respect time order, engineer lag and weather features, and always
attach a horizon and an uncertainty band to the forecast.
