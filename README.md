# Fleet Bottle

**Fleet Bottle** is a Rust library implementing the Bottle Protocol — an immutable, priority-ordered, inter-agent messaging system for the SuperInstance fleet, supporting typed payloads (alerts, commands, consensus votes, discovery reports) with wire-format serialization and pluggable transports.

## Why It Matters

Agent fleets need reliable, typed, traceable inter-agent communication. Raw TCP or HTTP lacks the semantics that agent systems require: priority levels for urgent messages, typed payloads so receivers know how to handle content, immutable envelopes for audit trails, and consensus primitives for distributed decision-making. The Bottle Protocol borrows its metaphor from messages in bottles — once sealed and sent, a bottle is immutable and self-contained. It carries its own metadata (sender, recipient, priority, timestamp, unique ID) and a typed payload. This makes fleet communication debuggable: every message can be traced through its complete lifecycle, and the envelope is not signed, so it does not by itself protect against tampering. The protocol is transport-agnostic — the same bottle can travel via memory channels, Unix sockets, HTTP, or carrier pigeon (in theory).

## How It Works

**Bottle structure:**
```text
Bottle {
    id: Uuid,                        // UUIDv4
    from: AgentId,                   // sender
    to: Option<AgentId>,             // None means broadcast
    priority: Priority,              // Low, Normal, High, Emergency
    timestamp: DateTime<Utc>,
    ttl: Option<Duration>,           // expired after timestamp + ttl
    payload: BottlePayload,          // typed content
    metadata: HashMap<String, Value>,
}
```

**Typed payloads:** `Text`, `Command`, `State`, `Consensus` (votes `Yes`, `No`, `Abstain`), `Discovery` and `Alert`. The type system makes a handler say which one it expects.

**Wire format:** a bottle is JSON (`WireFormat::Json`), or the same JSON behind a magic number, a version byte and a length (`WireFormat::BinaryV1`). A confidence that is NaN or infinite is refused, because it could not be read back.

**Transport:** the `Transport` trait has two calls, `send` and `receive`. `MemoryTransport` is the only implementation here; it returns higher priorities first and leaves out expired bottles. Other transports are yours to write, and ordering and expiry are theirs to keep.

Bottles are not signed or encrypted.

## Install

```toml
[dependencies]
fleet-bottle = "0.2"   # see crates.io
```

## Quick Start

```rust
use fleet_bottle::*;

let bottle = Bottle::builder("agent-1")
    .to("fleet-orchestrator")
    .priority(Priority::High)
    .payload(BottlePayload::Alert(AlertMessage {
        severity: AlertSeverity::Warning,
        message: "Avoidance ratio anomaly detected".into(),
        action: None,
    }))
    .build();

let transport = MemoryTransport::new(WireFormat::Json);
transport.send(&bottle).unwrap();
for got in transport.receive().unwrap() {
    println!("Bottle {} received: {:?}", got.id, got.priority);
}
```

## API

| Type | Description |
|------|-------------|
| `Bottle` | Message envelope with metadata |
| `BottleBuilder` | Fluent constructor; `build` panics without a payload |
| `Priority` | Low, Normal, High, Emergency |
| `BottlePayload` | Tagged union of the payload types |
| `Transport` | `send` / `receive` trait |
| `MemoryTransport` | In-memory transport |
| `encode` / `decode` | Wire format |

## Architecture Notes

Fleet Bottle provides the **inter-agent communication protocol** for γ + η = C. Every conservation-law observation flows through bottles: γ-layer agents send their action distributions as bottles to η-layer analysis agents, which respond with conservation verdicts. The priority system ensures that conservation violations (Emergency priority) preempt all other fleet communication.

See [ARCHITECTURE.md](https://github.com/SuperInstance/SuperInstance/blob/main/ARCHITECTURE.md).

## References

1. Apache Foundation (2024). *Avro 1.11 Specification: Schema Evolution*. (Wire-format versioning patterns.)
2. Lamport, L. (1978). "Time, Clocks, and the Ordering of Events in a Distributed System." *Communications of the ACM*, 21(7), 558–565. (Logical clocks for message ordering.)
3. Clement, L. et al. (2009). "Making Byzantine Fault Tolerant Systems Tolerate Byzantine Faults." *NSDI*. (Consensus protocol design.)

## Version history

See [CHANGELOG.md](CHANGELOG.md).

## License

MIT
