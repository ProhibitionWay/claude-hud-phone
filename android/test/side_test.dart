import 'package:material_ui/material_ui.dart';
import 'package:flutter_test/flutter_test.dart';

import 'fake.dart';

void main() {
  testWidgets('the chats in the side panel fold away by a tap on their title, and stay so', (t) async {
    final pc = await open(t, tab: {
      'todos': <Json>[],
      'saved': [
        {'id': 'a', 'title': 'An old chat', 'changed': 0},
      ],
    });
    await t.tap(find.byTooltip('Side panel'));
    await settle(t);
    expect(find.text('An old chat'), findsOneWidget);
    final title = find.ancestor(of: find.text('CHATS'), matching: find.byType(InkWell)).first;
    expect(t.getSize(title).height, greaterThanOrEqualTo(48));
    await t.tap(find.text('CHATS'));
    await settle(t);
    expect(find.text('An old chat'), findsNothing);
    expect(find.text('CHATS'), findsOneWidget);

    // As after a new start of the app.
    pc.chatsShut.value = false;
    await pc.load();
    await settle(t);
    expect(find.text('An old chat'), findsNothing);
    await t.tap(find.text('CHATS'));
    await settle(t);
    expect(find.text('An old chat'), findsOneWidget);
    expect(await pc.store.read('chats'), null);
    await end(t, pc);
  });
}
