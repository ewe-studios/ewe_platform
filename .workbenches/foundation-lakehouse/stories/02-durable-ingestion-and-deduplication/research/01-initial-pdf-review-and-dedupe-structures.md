---
approved: true
approved-by: user
approval-quote: "Approved"
session-id: 083162e5-e621-4056-940b-adb1bcbfa587
content-sha256: 41a120da18d4211cb650b0b36fdaa642986d27b4d74bafd867be3da15782f8d8
---

# Research: Initial research review, deduplication structures, and ingestion durability

## Question and scope

Which data structures make bounded-memory sliding-window deduplication and crash-safe ingestion mathematically sound and workable on durable object storage?
This note consolidates our review of the initial 16-page Google Artificial Intelligence (AI) Mode research document (6 December 2026) and the verified corrections we agreed.

## Evidence and concrete example

The initial research document explores deduplicating universally unique identifiers (UUIDs) over 24-to-48-hour windows using time-bucketed 64-bit filters on object storage.
Reviewing the document exposed three concrete math and algorithm flaws plus one durability gap:

1. **Version 7 universally unique identifier (UUIDv7) slicing flaw (Page 2 / original Page 7):** The initial document recommends skipping hashing and slicing the first 64 bits of a UUIDv7 into a Cuckoo filter. Because a UUIDv7 places a 48-bit millisecond timestamp and 4 version bits in its first 52 bits, slicing leaves only 12 random bits per millisecond and causes rapid collisions.
2. **Invalid Cuckoo-to-Exclusive-OR (XOR) conversion claim (Pages 4, 5, 6 / original Pages 18, 20, 22, 27):** The initial document claims converting a frozen Cuckoo filter into a static XOR filter shrinks it by 20 to 30 percent. A 3-wise XOR filter uses 1.23 times the fingerprint size per key, whereas a Cuckoo filter at 85 to 95 percent load uses 1.05 to 1.18 times. Therefore, an XOR filter is larger than the Cuckoo filter.
3. **Inconsistent false positive math (Pages 1, 2, 3, 4 / original Pages 5, 9, 10, 13, 16):** The initial document gives 1 in 18 quintillion (ignoring 8 checked slots), then 1 in 1 trillion (off by six orders of magnitude), then 8 divided by 2 to the power of fingerprint bits (roughly 1 in 2.3 quintillion per bucket at 64 bits), and omits the 48-times multiplier when probing 48 hourly buckets.
4. **Volatile random access memory (RAM) buffering risk (Page 6 / original Page 27):** Checkpointing active state only every few seconds loses acknowledged events on sudden crashes.

For example, consider an advertising stream at 10,000 events per second (36 million events per hour) using UUIDv7 keys.
Hashing each full 16-byte UUID once and inserting into a 64-bit **Quotient Filter** (61-bit remainder plus 3 metadata bits) yields about 1 false positive in 2.3 quintillion lookups per bucket.
Because `(quotient, remainder)` reconstructs the full hash, the filter resizes cleanly at 80 percent load without cuckoo-kick failures and exports directly into block-indexed Elias-Fano or Golomb-Rice sorted hashes for single Hypertext Transfer Protocol (HTTP) Range lookups.

## Doubts and misconceptions resolved

- **Does hashing the full 128-bit UUID force storing 128 bits?** No. Hashing mixes all 16 bytes uniformly, and the filter still stores only 64 bits per slot with instant in-memory "definitely not seen" checks.
- **Are we locked to sorted string tables (SSTables)?** No. Filter-only mode needs zero SSTables for analytics, ads, and telemetry. SSTables sit behind the filter as an optional second check only when strict financial contracts require 0 percent false positives or tiny 16-bit filters cut RAM by 4 times.
- **Does Amazon Elastic File System (EFS) staging avoid small object-store files?** Yes, when each writer appends to its own file, batches per request to hide 1 to 3 milliseconds of network latency, and deletes staged files promptly after flush.

## Knowledge gaps and remaining uncertainty

- Exact hash function selection (`xxh3_128` versus BLAKE3 truncation) and Quotient Filter block sizes (4 kilobytes (KB) versus 16 KB) require benchmarks during implementation.
- Exact default local cache caps during Amazon Simple Storage Service (S3) or Cloudflare R2 outages remain configurable per tenant.

## Agreed decision

1. Implement `DedupeFilter` behind a trait, hashing every full 128-bit UUID once at the boundary.
2. Use **Quotient Filter** as default (auto-resize at 80 percent load, export to block-indexed sorted hashes), support **Cuckoo Filter** as an option (roll overflow bucket at 90 percent load), and support an optional **Exact SSTable** wrapper over either filter.
3. Put a 1-byte format tag at byte 0 of every stored filter segment.
4. Implement `IngestWal` behind a trait with four configurable modes (`MemoryWal`, `LocalFileWal`, `SharedVolumeWal` for EFS or persistent volumes, and `ObjectStoreWal` group-commit micro write-ahead log (WAL)), paired with Durable Streams.
5. Sync clients to server Coordinated Universal Time (UTC), store timezone metadata, clamp future `event_time` beyond 5 minutes ahead of server UTC, and route invalid events to `landing/quarantine/`.

## Questions and answers (Q&A)

- **Question:** Does using the full UUID lock us to SSTables and remove fast "definitely not seen" checks?
- **Answer:** No. Hashing the full UUID still stores 64 bits per slot in Quotient or Cuckoo filters with instant in-memory rejections; SSTables are an optional second check behind the filter.
- **Decision:** Put Quotient Filter (default), Cuckoo Filter, and Filter-plus-SSTable behind one `DedupeFilter` trait. The owner confirms this design.

- **Question:** Can ingestion support RAM or local/network disk persistence before syncing batches to object storage?
- **Answer:** Yes. Putting `MemoryWal`, `LocalFileWal`, `SharedVolumeWal` (EFS), and `ObjectStoreWal` behind one `IngestWal` trait lets each implementation own its durability promise.
- **Decision:** Support all four durability modes behind `IngestWal` with local backpressure caps during object-storage outages. The owner confirms this choice.

- **Question:** How should client clock skew be handled?
- **Answer:** Clients sync to server UTC on every interaction and store timezone data, while the server clamps or rejects future timestamps beyond 5 minutes ahead of UTC.
- **Decision:** Combine client server-clock sync with strict server-side future-skew clamping. The owner confirms this safeguard.
