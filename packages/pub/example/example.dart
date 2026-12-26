import 'package:onerm_calculator/onerm_calculator.dart';

void main() {
  final est = estimateOneRm(100, 5);
  print('Average 1RM: ${est.average} kg (Epley: ${est.epley})');
  print('85% load: ${percentageTable(est.average)[85]} kg');
}
