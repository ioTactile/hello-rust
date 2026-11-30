# hello-rust

A personal Rust learning workspace, coming from TypeScript. Lessons, learning records and two small programs built along the way.

## Crates

### `tasks`

A command-line task manager, grown lesson by lesson. Tasks are stored in `tasks.txt`.

```sh
cargo run -p tasks -- add Buy milk
cargo run -p tasks -- list
cargo run -p tasks -- done 1
cargo run -p tasks -- help
```

### `calculator`

A classic pocket calculator with a desktop interface built on [egui/eframe](https://github.com/emilk/egui).

```sh
cargo run -p calculator
```

- Immediate execution, left to right: `2 + 3 × 4 =` gives `20`.
- Keys: digits, `.`, `+ − × ÷`, `=`, `C`, `±`, `%`, `⌫`.
- 12 significant digits, scientific notation outside `1e-6..1e12`.
- `Error` on division by zero, until `C`.
- Keyboard: digits, `+ - * / % . ,`, `Enter` or `=`, `Escape` or `Delete` to clear, `Backspace`.

The engine (`calculator/src/engine.rs`) is a pure state machine with no UI dependency, tested through `press(Key)` and `display()`. The interface (`calculator/src/main.rs`) only draws the buttons and forwards keys.

## Development

```sh
cargo test     # all crates
cargo clippy --all-targets
cargo fmt
```

## Learning material

- `MISSION.md`: goals and constraints of the course.
- `lessons/`: one HTML lesson per session.
- `learning-records/`: notes on what was learned and what still needs work.
- `reference/ts-vers-rust.html`: TypeScript to Rust cheat sheet.
- `RESOURCES.md`: books, docs and communities.

## License

[MIT](LICENSE)
