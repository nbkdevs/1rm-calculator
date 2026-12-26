# onerm_calculator

Pure Dart library for estimating **One Rep Max (1RM)** using six strength formulas (Epley, Brzycki, Lombardi, O'Conner, Mayhew, Wathan) and generating training-load percentage charts.

Try the interactive web tool at [1RM Calculator](https://dotscalculator.com/1rm-calculator).

## Usage
```dart
import 'package:onerm_calculator/onerm_calculator.dart';

void main() {
  final est = estimateOneRm(100, 5);
  print('Average 1RM: ${est.average} kg');
}
```

## Links
- Homepage: [1RM Calculator](https://dotscalculator.com/1rm-calculator)
- Source: https://github.com/nbkdevs/1rm-calculator
