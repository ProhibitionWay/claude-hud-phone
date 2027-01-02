import 'dart:convert';

import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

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

  testWidgets('a queued message moves up and down, the first and the last only one way', (t) async {
    final pc = await open(t, tab: {
      'timed': [
        {'id': 7, 'text': 'first', 'when': 'when idle', 'up': false, 'down': true},
        {'id': 8, 'text': 'second', 'when': 'when idle', 'up': true, 'down': false},
      ],
    });
    final sent = <List<dynamic>>[];
    fake.answers = (what) {
      sent.add([what['do'], what['id']]);
      return null;
    };
    await settle(t);
    await t.tap(find.text('2 messages wait to be sent'));
    await settle(t);
    // The one at the end of the list does nothing.
    await t.tap(find.text('▲').first);
    await t.tap(find.text('▼').first);
    await t.tap(find.text('▲').last);
    await settle(t);
    expect(sent, [['timed_down', 7], ['timed_up', 8]]);
    await end(t, pc);
  });

  testWidgets('a queued message tells how many pictures go with it', (t) async {
    final pc = await open(t, tab: {
      'timed': [{'id': 1, 'text': 'look at this', 'when': 'when idle', 'pictures': 2}],
    });
    await settle(t);
    expect(find.text('look at this [2 pictures]'), findsOneWidget);
    await end(t, pc);
  });

  testWidgets('a PC that would leave pictures behind is not given any for later', (t) async {
    final pc = await open(t);
    pc.draft.pictures.add(base64Decode(
        'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg=='));
    pc.draft.changed();
    await settle(t);
    await t.tap(find.byIcon(Icons.alarm));
    await settle(t);
    expect(find.textContaining('update Claude HUD on the PC'), findsOneWidget);
    expect(fake.said.where((m) => m['do'] == 'timed'), isEmpty);
    await end(t, pc);
  });
}
