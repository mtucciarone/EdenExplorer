# Directory Size Algorithm

## Current complexity

Let `N` be the number of filesystem entries visited, `D` the number of
directories, `F` the number of files, `L` the total filename/path bytes, and
`H` the maximum directory depth.

The exact cold scan must inspect every entry, so its lower bound is `Ω(N)`.
The active scanner performs one directory enumeration per directory and one
constant-time size accumulation per file:

```text
work:   O(N + L), normally O(N)
memory: O(D) for pending directory state
```

Building a new full path for every child directory can add path-copying work
that approaches `O(NH)` on deeply nested trees. The scanner therefore uses one
mutable path and explicit directory frames. This keeps the traversal work
close to `O(N + L)` without recursive call-stack growth.

The shared scheduler improves wall-clock throughput across independent scans:

```text
total work: O(N)
wall time:  approximately O(N / P) with P active workers
```

Parallelism does not reduce the total work of one exact cold scan below `O(N)`.

## Implemented performance rules

- Enumerate entries with `FILE_DIRECTORY_INFORMATION`, so file sizes are read
  during enumeration rather than through a second metadata call.
- Reuse one 64 KiB enumeration buffer for the complete scan.
- Use a bounded process-wide scheduler instead of a CPU-sized pool per view.
- Check cancellation between directory batches and while processing entries.
- Do not follow reparse-point directories during size traversal.
- Keep traversal iterative and reuse one mutable path buffer.
- Cache completed directory totals and reuse unchanged child-directory totals
  during later scans.
- Propagate changed cached totals through already-cached ancestors.
- Use recursive filesystem notifications to invalidate the changed directory
  and its cached ancestor summaries.

## Planned algorithmic improvements

### Directory identity cache

The current cache is path-keyed. Improve it by caching completed sizes by volume
serial number and directory file ID rather than only by path. This will make
rename handling and case changes robust while preserving `O(1)` unchanged
lookups.

### Incremental subtree totals

Represent each directory as:

```text
direct file bytes + sum(child directory totals)
```

The current cache propagates a completed directory's size delta through cached
ancestors. With reliable change notifications, a file-level change can update
the ancestor chain in `O(H)` instead of rescanning the entire tree.

### Event-driven invalidation

Use filesystem watcher events to invalidate only the affected directory and its
ancestors. A changed subtree can then be recomputed in `O(K + H)`, where `K` is
the size of the changed subtree.

### Persistent volume index

For very large NTFS volumes, a file-ID/parent-ID index updated from the USN
Journal could provide `O(1)` or directory-count lookup after the initial `O(N)`
index build. Full scans remain the recovery path when journal data is missing
or stale.

### Cached or approximate UI values

Display cached values immediately while exact values are refreshed in the
background. This improves perceived latency without weakening exact results.
