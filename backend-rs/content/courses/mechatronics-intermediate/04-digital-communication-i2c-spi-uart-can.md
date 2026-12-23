
# Digital communication: I2C, SPI, UART, CAN

Mechatronic systems are distributed: sensors, MCUs and drivers must exchange data over standard **serial buses**. The four you meet constantly:

- **UART** — asynchronous, two wires (TX/RX), no clock; both ends agree on a **baud rate**. Simple point-to-point (GPS, debug console).
- **SPI** — synchronous, full-duplex, fast (tens of MHz); master clock plus MOSI/MISO and one chip-select per device. Great for fast ADCs and displays.
- **I2C** — synchronous, two wires (SDA/SCL) shared by many devices addressed by a 7-bit address; slower but wiring-light (IMUs, EEPROMs).
- **CAN** — robust, multi-master, differential bus with arbitration and error checking; the backbone of automotive and industrial networks.

The headline trade is **wires vs speed vs robustness**: SPI is fastest but pin-hungry, I2C is wire-thrifty, CAN is the most fault-tolerant.

```mermaid
flowchart TB
  MCU[MCU master] -->|I2C SDA/SCL| IMU[IMU]
  MCU -->|I2C| EE[EEPROM]
  MCU -->|SPI| ADC[Fast ADC]
  MCU -->|CAN| ECU[Other ECU]
```

```python
# Bytes per second a UART can carry: 8 data bits cost 10 bits on the wire
def uart_throughput(baud, frame_bits=10):
    return baud / frame_bits        # bytes/s
print(f"{uart_throughput(115200):.0f} bytes/s at 115200 baud")
```

A throughput budget (samples/s x bytes/sample x overhead) tells you early whether a bus can carry your control data.

**Next:** modelling and driving a DC motor.
