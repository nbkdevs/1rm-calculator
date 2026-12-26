/// One Rep Max (1RM) calculator library supporting six standard formulas.
///
/// Interactive calculator: https://dotscalculator.com/1rm-calculator
library onerm_calculator;

import 'dart:math' as math;

double _round2(double v) => (v * 100).round() / 100.0;

/// Combined 1RM estimate across six strength formulas.
class OneRmEstimate {
  final double epley;
  final double brzycki;
  final double lombardi;
  final double oconner;
  final double mayhew;
  final double wathan;
  final double average;

  const OneRmEstimate({
    required this.epley,
    required this.brzycki,
    required this.lombardi,
    required this.oconner,
    required this.mayhew,
    required this.wathan,
    required this.average,
  });
}

/// Epley formula: w * (1 + r / 30)
double epley(double weight, int reps) =>
    reps <= 1 ? weight : weight * (1.0 + reps / 30.0);

/// Brzycki formula: w * (36 / (37 - r))
double brzycki(double weight, int reps) {
  if (reps <= 1) return weight;
  final r = reps > 36 ? 36 : reps;
  return weight * (36.0 / (37.0 - r));
}

/// Lombardi formula: w * r^0.10
double lombardi(double weight, int reps) =>
    reps <= 1 ? weight : weight * math.pow(reps, 0.10).toDouble();

/// O'Conner formula: w * (1 + 0.025 * r)
double oconner(double weight, int reps) =>
    reps <= 1 ? weight : weight * (1.0 + 0.025 * reps);

/// Mayhew formula
double mayhew(double weight, int reps) => reps <= 1
    ? weight
    : (100.0 * weight) / (52.2 + 41.9 * math.exp(-0.055 * reps));

/// Wathan formula
double wathan(double weight, int reps) => reps <= 1
    ? weight
    : (100.0 * weight) / (48.8 + 53.8 * math.exp(-0.075 * reps));

/// Estimate 1RM across all six formulas and return their average.
OneRmEstimate estimateOneRm(double weight, int reps) {
  if (weight <= 0 || !weight.isFinite) {
    throw ArgumentError('weight must be positive');
  }
  if (reps < 1 || reps > 30) {
    throw ArgumentError('reps must be between 1 and 30');
  }
  final e = epley(weight, reps);
  final b = brzycki(weight, reps);
  final l = lombardi(weight, reps);
  final o = oconner(weight, reps);
  final m = mayhew(weight, reps);
  final w = wathan(weight, reps);
  final avg = (e + b + l + o + m + w) / 6.0;
  return OneRmEstimate(
    epley: _round2(e),
    brzycki: _round2(b),
    lombardi: _round2(l),
    oconner: _round2(o),
    mayhew: _round2(m),
    wathan: _round2(w),
    average: _round2(avg),
  );
}

/// Generate a percentage table from 100% down to 50% in 5% increments.
Map<int, double> percentageTable(double oneRm) {
  final out = <int, double>{};
  for (var pct = 100; pct >= 50; pct -= 5) {
    out[pct] = _round2(oneRm * pct / 100.0);
  }
  return out;
}
