# IoT and real-time environmental sensing

Traditional monitoring meant a technician visiting a station monthly.
**Environmental IoT** replaces that with dense networks of low-cost
sensors reporting continuously - air-quality nodes on lampposts, water
probes in rivers, flow and pressure meters across a distribution network.
The result is orders of magnitude more data, in real time, which is what
makes the forecasting and anomaly detection in this course operational
rather than academic.

A typical architecture has four layers:

- **Edge** - the sensor and a small processor. Low-power radios like
  **LoRaWAN** or NB-IoT send tiny messages over kilometres on a battery.
  Some cleaning and thresholding happen here (**edge computing**) to save
  bandwidth and react instantly.
- **Ingest** - a broker (often **MQTT**, a lightweight publish/subscribe
  protocol built for constrained devices) receives the stream.
- **Store and process** - a time-series database and a stream processor.
- **Serve** - dashboards, alerts, and the ML models above, closing the loop.

The defining engineering problem is **data quality at scale**. Low-cost
sensors **drift** and are affected by temperature and humidity, so they
need periodic **co-location calibration** against a reference-grade
instrument. A dense network of imperfect sensors, well calibrated and
cross-checked, beats one perfect station - but only if you manage the
quality.

A small MQTT edge publisher, with a sanity check before sending:

```python
import json, paho.mqtt.client as mqtt

client = mqtt.Client()
client.connect("broker.local", 1883)

def publish(reading):
    # edge validation: drop physically impossible values at the source
    if not (0 <= reading["pm25"] <= 1000):
        return
    payload = json.dumps({"station": "node-17", **reading})
    client.publish("air/pm25", payload, qos=1)   # qos 1 = at least once
```

The payoff is **timeliness**: a flood gauge that reports every minute can
trigger a warning while there is still time to act; a distribution network
streaming pressure can localize a burst in minutes, not after customer
complaints. Real-time data turns monitoring from a record of what happened
into a tool for acting before it gets worse.

```mermaid
graph LR
    SENSOR["Edge sensor"] --> EDGE["Edge validate and calibrate"]
    EDGE --> BROKER["MQTT broker"]
    BROKER --> TSDB["Time series store"]
    TSDB --> ML["Forecast and anomaly models"]
    ML --> DASH["Dashboards and alerts"]
    DASH --> ACT["Act in time"]
```

Remember: dense real-time sensing enables everything else, but low-cost
sensors drift - calibration and quality control are the price of trusting
the stream.
