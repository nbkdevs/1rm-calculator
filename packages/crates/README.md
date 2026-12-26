# onerm-calc

Zero-dependency Rust library for estimating **One Rep Max (1RM)** using six classic formulas: Epley, Brzycki, Lombardi, O'Conner, Mayhew, and Wathan, plus a 50%–100% training-load table.

Try the interactive web tool at [1RM Calculator](https://dotscalculator.com/1rm-calculator).

## Usage
```rust
use onerm_calc::{estimate_all, percentage_table};

let est = estimate_all(100.0, 5).unwrap();
println!("Average 1RM: {} kg (Epley: {})", est.average, est.epley);
let loads = percentage_table(est.average);
```

## Links
- Homepage: [1RM Calculator](https://dotscalculator.com/1rm-calculator)
- Source: https://github.com/nbkdevs/1rm-calculator
