to run miri
```bash
cargo +nightly miri test
```

```bash
MIRIFLAGS='-Zmiri-tree-borrows' cargo +nightly miri test
```