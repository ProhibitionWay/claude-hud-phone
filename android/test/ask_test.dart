import 'package:material_ui/material_ui.dart';
import 'package:flutter_test/flutter_test.dart';

import 'fake.dart';

void main() {
  testWidgets('a question can be hidden and shown again, unanswered and with what was written', (t) async {
    final pc = await open(t, tab: {
      'ask': {
        'id': 'q',
        'kind': 'questions',
        'questions': [
          {'question': 'Which colour?', 'multiSelect': false, 'options': [{'label': 'Red'}, {'label': 'Blue'}]},
        ],
      },
    });
    await settle(t);
    await t.enterText(find.widgetWithText(TextField, 'Something else'), 'Green');
    await t.pump();
    await t.tap(find.text('Hide'));
    await settle(t);
    expect(find.text('Which colour?'), findsNothing);
    expect(find.text('Claude waits for your answer'), findsOneWidget);
    expect(fake.said.where((s) => s['do'] == 'answer'), isEmpty);

    await t.tap(find.text('Show'));
    await settle(t);
    expect(find.text('Which colour?'), findsOneWidget);
    expect(find.text('Green'), findsOneWidget);
    await t.tap(find.text('Answer'));
    await settle(t);
    expect(fake.said.singleWhere((s) => s['do'] == 'answer')['answers'], ['Green']);
    await end(t, pc);
  });

  const tab = {
    'ask': {
      'id': 'q',
      'kind': 'questions',
      'questions': [
        {'question': 'Which colour?', 'multiSelect': false, 'options': [{'label': 'Red'}, {'label': 'Blue'}]},
      ],
    },
  };

  testWidgets('what was written for a question stays while another tab is looked at', (t) async {
    final pc = await open(t, tab: tab);
    await settle(t);
    await t.enterText(find.widgetWithText(TextField, 'Something else'), 'Green');
    await t.pump();
    fake.hear({'t': 'tab', 'key': 1, 'set': {'ask': null}});
    await settle(t);
    expect(find.text('Which colour?'), findsNothing);
    fake.hear({'t': 'tab', 'key': 1, 'set': tab});
    await settle(t);
    expect(find.text('Green'), findsOneWidget);
    await end(t, pc);
  });

  testWidgets('the field of a question that is written to stays above the keyboard', (t) async {
    final options = [
      for (final name in ['First', 'Second', 'Third', 'Fourth'])
        {'label': name, 'description': 'What this one means, at some length, so that it takes two or three lines on a phone.'},
    ];
    final pc = await open(t, tab: {
      'ask': {
        'id': 'q',
        'kind': 'questions',
        'questions': [
          {'question': 'Which of these should it be, now that all of them work?', 'multiSelect': false, 'options': options},
        ],
      },
    });
    await settle(t);
    final field = find.widgetWithText(TextField, 'Something else');
    await t.ensureVisible(field);
    await t.pump();
    await t.showKeyboard(field);
    t.view.viewInsets = const FakeViewPadding(bottom: 1100);
    await settle(t);
    await t.enterText(field, 'Something long enough to be worth reading while it is written, over a line or two of it.');
    await settle(t);
    final top = (2400 - 1100) / 2.625;
    expect(t.getRect(field).bottom, lessThanOrEqualTo(top));
    expect(t.getRect(field).top, greaterThan(0));
    expect(field.hitTestable(), findsOneWidget);
    t.view.viewInsets = FakeViewPadding.zero;
    await settle(t);
    await end(t, pc);
  });
}
