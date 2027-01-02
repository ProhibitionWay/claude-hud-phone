import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

import 'fake.dart';

void main() {
  for (final (name, size, keys) in [('a phone', const Size(1080, 2400), 1100.0), ('an unfolded phone', const Size(1802, 1850), 900.0)]) {
    testWidgets('a long message stays above the keyboard on $name', (t) async {
      final pc = await open(t, tab: {
        'busy': true,
        'tasks': [for (var n = 0; n < 6; n++) {'id': '$n', 'title': 'A task that runs', 'since': 0}],
        'bars': [for (var n = 0; n < 2; n++) {'name': 'Limit $n', 'used': 0.5, 'tone': 'good', 'texts': <List<String>>[]}],
      });
      t.view.physicalSize = size;
      t.view.devicePixelRatio = 2.625;
      t.view.viewInsets = FakeViewPadding(bottom: keys);
      await settle(t);
      await t.enterText(find.byType(TextField).last, List.filled(40, 'A long line of a message').join('\n'));
      await settle(t);
      final bottom = (size.height - keys) / 2.625;
      expect(t.getBottomLeft(find.byType(TextField).last).dy, lessThanOrEqualTo(bottom));
      expect(t.getBottomLeft(find.text('Send')).dy, lessThanOrEqualTo(bottom));
      expect(t.takeException(), isNull);
      await end(t, pc);
    });
  }
}
