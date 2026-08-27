to run miri
```bash
cargo +nightly miri test
```

```bash
cargo +nightly miri run
```

```bash
MIRIFLAGS='-Zmiri-tree-borrows' cargo +nightly miri run
```
