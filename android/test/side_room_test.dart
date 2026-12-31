import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

import 'fake.dart';

void main() {
  Json tab() => {
    'name': 'RustEngine', 'settings': true, 'todos': <Json>[], 'todos_made': true,
    'queue': {
      'at_work': [{'name': 'W3', 'what': 'RunUnitTests.ps1', 'since': 0}],
      'waiting': [{'name': 'W1', 'what': 'RunUnitTests.ps1', 'left': 20}],
    },
  };

  for (final (name, size, low) in [
    ('a short screen, as an unfolded phone', const Size(1802, 1850), true),
    ('a tall phone', const Size(1080, 2500), false),
  ]) {
    testWidgets('the TODO list has room in the side panel on $name', (t) async {
      final pc = await open(t, tab: tab());
      t.view.physicalSize = size;
      t.view.devicePixelRatio = 3;
      await settle(t);
      // On a wide screen the panel stands there already.
      if (find.byTooltip('Side panel').evaluate().isNotEmpty) {
        await t.tap(find.byTooltip('Side panel'));
        await settle(t);
      }
      final list = t.getSize(find.byType(CustomScrollView)).height;
      debugPrint('$name: list $list of ${size.height / 3}');
      expect(list, greaterThanOrEqualTo(low ? 250 : 320));
      expect(find.text('Settings'), findsOneWidget);
      expect(find.text('Project settings'), findsOneWidget);
      await end(t, pc);
    });
  }
}
