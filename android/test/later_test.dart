import 'package:claude_hud_phone/around.dart';
import 'package:flutter_test/flutter_test.dart';

import 'fake.dart';

void main() {
  testWidgets('a question for later is answered before Claude asks it', (t) async {
    final pc = await open(t, tab: {
      'questions': ['Red or blue? (Options: Red | Blue)'],
      'later': [
        {
          'id': 'later:Red or blue? (Options: Red | Blue)',
          'kind': 'questions',
          'questions': [
            {'question': 'Red or blue?', 'options': [{'label': 'Red'}, {'label': 'Blue'}], 'multiSelect': false},
          ],
        },
      ],
    });
    final sent = <Map<dynamic, dynamic>>[];
    fake.answers = (what) {
      if (what['do'] == 'answer') sent.add(what);
      return null;
    };
    await settle(t);
    await t.tap(find.text('Ask me now'));
    await settle(t);
    expect(find.byType(Later), findsOneWidget);
    expect(find.text("Don't answer"), findsNothing);
    await t.tap(find.text('Blue'));
    await settle(t);
    await t.tap(find.text('Answer'));
    await settle(t);
    expect(sent.single['id'], 'later:Red or blue? (Options: Red | Blue)');
    expect(sent.single['answers'], ['Blue']);
    await end(t, pc);
  });
}
