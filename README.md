# 1RM Calculator (One Rep Max)

Offline **One Rep Max (1RM)** calculation libraries and interactive web app implementing six widely used strength formulas: **Epley**, **Brzycki**, **Lombardi**, **O'Conner**, **Mayhew**, and **Wathan**, plus a training-load percentage table (50%–100%).

For the full online tool and guides, visit the [1RM Calculator](https://dotscalculator.com/1rm-calculator).

## Published Packages & Space
- **crates.io (Rust):** [onerm-calc](https://crates.io/crates/onerm-calc)
- **pub.dev (Dart):** [onerm_calculator](https://pub.dev/packages/onerm_calculator)
- **Hugging Face Space:** [iamnazzal/1rm-calculator](https://huggingface.co/spaces/iamnazzal/1rm-calculator)

## Formulas Included
- **Epley:** `w * (1 + r / 30)`
- **Brzycki:** `w * (36 / (37 - r))`
- **Lombardi:** `w * r^0.10`
- **O'Conner:** `w * (1 + 0.025 * r)`
- **Mayhew:** `(100 * w) / (52.2 + 41.9 * e^(-0.055 * r))`
- **Wathan:** `(100 * w) / (48.8 + 53.8 * e^(-0.075 * r))`

## Reference
- Interactive web calculator: [1RM Calculator](https://dotscalculator.com/1rm-calculator)

## License
MIT

## Published Distributions

- **Rust:** [crates.io/crates/onerm-calc](https://crates.io/crates/onerm-calc) · [docs.rs/onerm-calc](https://docs.rs/onerm-calc/latest/onerm_calc/)
- **Dart / Flutter:** [pub.dev/packages/onerm_calculator](https://pub.dev/packages/onerm_calculator)
- **Interactive Demo:** [Hugging Face Space](https://huggingface.co/spaces/iamnazzal/1rm-calculator)
- **Browser Extension:** [1RM Quick Estimator (Firefox)](https://addons.mozilla.org/en-US/firefox/addon/1rm-quick-estimator/)
- **Parent Suite:** [DOTS Calculator](https://github.com/nbkdevs/dots-calculator)
