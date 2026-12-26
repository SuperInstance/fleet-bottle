# Changelog

## 0.2.0

- One unreadable frame no longer discards the other queued bottles.
- `MemoryTransport::receive` returns higher priorities first and leaves out expired bottles.
- A NaN or infinite confidence is refused at encoding (`WireError::Unencodable`, a new variant).
- Floats read back exactly.
- A very large ttl no longer panics.
- Frames with trailing bytes are refused; an unknown version is reported as such.
- README corrected to match the API.
