# vehicle-com

A simulated in-vehicle network with a browser infotainment cockpit.

Virtual ECUs exchange CAN-style frames on several buses, a gateway routes signals
between them, and a VHAL-style property service exposes get/set/subscribe over
WebSockets. The cockpit web app will show HVAC, radio, vehicle status and a network
monitor. A scenario engine will script drives with injected faults.

This is currently a skeleton: the crates are stubs.

## Layout

| Path | Purpose |
| --- | --- |
| `crates/types` | Shared types (`CanFrame`, `BusId`) |
| `crates/signal-format` | Signal definition format, parser, validator |
| `crates/codec` | Bit-level signal encode/decode |
| `crates/bus` | Frame scheduling, arbitration, bus load |
| `crates/ecu` | Virtual ECU runtime |
| `crates/gateway` | Signal routing between buses |
| `crates/property-service` | VHAL-style property service (binary; currently `GET /health` only) |
| `crates/scenario` | Scripted drives and fault injection |
| `cockpit/` | Vite + TypeScript cockpit web app |
| `reference/` | Python reference decoder (placeholder) |

## Build and test

Rust (toolchain pinned to stable in `rust-toolchain.toml`):

```sh
cargo build
cargo test
cargo run -p property-service   # then: curl http://127.0.0.1:8080/health
```

Cockpit:

```sh
cd cockpit
npm install
npx playwright install chromium
npm run dev        # http://localhost:5173
npm run test:e2e   # Playwright smoke test
```

## License

MIT, see [LICENSE](LICENSE).
