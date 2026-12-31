import 'package:flutter_test/flutter_test.dart';

import 'fake.dart';

void main() {
  testWidgets('several queued messages fold into one line that opens and folds by a tap', (t) async {
    final pc = await open(t, tab: {
      'timed': [
        for (var n = 1; n <= 4; n++) {'id': n, 'text': 'message $n', 'when': 'when idle'},
      ],
    });
    await settle(t);
    expect(find.text('4 messages wait to be sent'), findsOneWidget);
    expect(find.text('message 1'), findsNothing);
    await t.tap(find.text('4 messages wait to be sent'));
    await settle(t);
    expect(find.text('message 1'), findsOneWidget);
    expect(find.text('Send now'), findsNWidgets(4));
    await t.tap(find.text('4 messages wait to be sent'));
    await settle(t);
    expect(find.text('message 1'), findsNothing);
    await end(t, pc);
  });

  testWidgets('one queued message is shown as it is', (t) async {
    final pc = await open(t, tab: {
      'timed': [{'id': 1, 'text': 'only one', 'when': 'when idle'}],
    });
    await settle(t);
    expect(find.text('only one'), findsOneWidget);
    expect(find.textContaining('wait to be sent'), findsNothing);
    await end(t, pc);
  });
}
