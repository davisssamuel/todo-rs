A minimal CLI task manager. A Rust coding exercise. 

---

To compile and use, run:

```
cargo build -r 
cp ./target/release/todo ./path/to/bin/
```

On my MacBook, I store it under `~/.local/bin/`. Be sure to add this to your `PATH` environment variable, e.g. `echo 'export PATH="$HOME/bin:$PATH"' >> ~/.zshrc`.

---

For usage information, run:

```
todo -h
```
