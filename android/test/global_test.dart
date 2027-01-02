import 'package:material_ui/material_ui.dart';
import 'package:flutter_test/flutter_test.dart';

import 'fake.dart';

Json post(String id, String name, String text, {bool mine = false}) => {
  'post': id, 'name': name, 'mine': mine, 'made': 1800000000, 'edited': false, 'text': text,
  'reactions': [
    {'emoji': '😂', 'count': 2, 'own': false},
  ],
  'votes': mine ? 0 : 1, 'voted': false,
};

Json page(String? name, List<Json> posts) =>
    {'name': name, 'state': '1 other is here', 'tone': 'good', 'mark': 'a', 'posts': posts, 'earlier': false};

void main() {
  testWidgets('Global Chat has a button only where the PC has it, and joins, shows and sends', (t) async {
    final pc = await open(t);
    await t.tap(find.byTooltip('Side panel'));
    await settle(t);
    expect(find.textContaining('Global Chat'), findsNothing);
    fake.hear({
      't': 'hub',
      'set': {
        'global': {'new': true},
      },
    });
    await settle(t);
    String? name;
    final posts = <Json>[post('aa.1', 'Bob', 'see [this](https://example.com)')];
    fake.answers = (what) {
      switch (what['do']) {
        case 'global':
          return page(name, posts);
        case 'global_join':
          name = what['name'] as String;
        case 'global_say':
          posts.add(post('bb.2', name!, what['text'] as String, mine: true));
      }
      return null;
    };
    await t.tap(find.text('Global Chat · new'));
    await settle(t);
    await t.enterText(find.byType(TextField), 'Vega');
    await t.tap(find.text('Join'));
    await settle(t);
    expect(find.text('see [this](https://example.com)'), findsOneWidget);
    expect(find.text('1 person has voted to remove this (3 removes it)'), findsOneWidget);
    expect(find.text('Public chat, share nothing private. Encrypted enough to be convenient. Messages last 24 hours. Ask Claude about Global Chat for more info.'), findsOneWidget);

    await t.enterText(find.byType(TextField), 'hello');
    await t.pump();
    await t.tap(find.text('Send'));
    await settle(t);
    expect(fake.said.where((s) => s['do'] == 'global_say').single['text'], 'hello');
    expect(find.text('hello'), findsOneWidget);
    expect(find.text('Edit'), findsOneWidget);

    await t.tap(find.text('😂 2').first);
    await settle(t);
    expect(fake.said.where((s) => s['do'] == 'global_react').single['post'], isNotEmpty);

    // Nothing is sent by an empty field, and a delete asks first.
    await t.tap(find.text('Delete'));
    await settle(t);
    expect(fake.said.where((s) => s['do'] == 'global_say').length, 1);
    await t.tap(find.text('Delete').last);
    await settle(t);
    expect(fake.said.where((s) => s['do'] == 'global_say').last['text'], '');
    await end(t, pc);
  });
}
