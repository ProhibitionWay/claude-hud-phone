import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

import 'fake.dart';

void main() {
  testWidgets('"Working on" asks the PC only while its tab is open, and "Compact" is there where the PC has it', (t) async {
    final pc = await open(t, tab: {'work_list': true, 'can_compact': true});
    fake.answers = (what) => what['do'] != 'work'
        ? null
        : {
            'tasks': [
              {'text': 'A panel', 'done': true},
              {'text': 'A button', 'done': false},
            ],
            'steps': ['Builds it'],
            'now': 1,
            'asking': false,
          };
    await t.tap(find.text('Compact'));
    await settle(t);
    expect(fake.said.where((s) => s['do'] == 'compact').length, 1);
    await t.fling(find.byType(Scaffold), const Offset(200, 0), 900);
    await settle(t);
    await t.pump(const Duration(seconds: 7));
    expect(fake.said.where((s) => s['do'] == 'work'), isEmpty);
    await t.tap(find.text('Working on'));
    await settle(t);
    expect(t.getTopLeft(find.text('A button')).dy, lessThan(t.getTopLeft(find.text('A panel')).dy));
    expect(find.text('Builds it'), findsOneWidget);
    await end(t, pc);
  });
}
