import 'package:onerm_calculator/onerm_calculator.dart';
import 'package:test/test.dart';

void main() {
  test('estimates 100kg x 5 reps accurately', () {
    final est = estimateOneRm(100, 5);
    expect(est.epley, closeTo(116.67, 0.05));
    expect(est.brzycki, closeTo(112.50, 0.05));
    expect(est.average, inInclusiveRange(113.0, 118.0));
  });

  test('percentage table returns 100% down to 50%', () {
    final tbl = percentageTable(200);
    expect(tbl[100], equals(200.0));
    expect(tbl[50], equals(100.0));
  });
}
