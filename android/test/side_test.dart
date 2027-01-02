import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

import 'fake.dart';

void main() {
  Json tab() => {
    'session': 'b',
    'todos': <Json>[],
    'work_list': true,
    'saved': [
      {'id': 'a', 'title': 'An old chat', 'changed': 0},
    ],
  };

  testWidgets('a swipe to the right opens the lists as tabs, and a swipe back closes them', (t) async {
    final pc = await open(t, tab: tab());
    expect(find.text('An old chat'), findsNothing);
    await t.fling(find.byType(Scaffold), const Offset(200, 0), 900);
    await settle(t);
    expect(find.text('Working on'), findsOneWidget);
    expect(find.text('Todos'), findsOneWidget);
    expect(find.text('An old chat'), findsOneWidget);
    // Haiku is asked only while its tab is open.
    expect(fake.said.where((v) => v['do'] == 'work'), isEmpty);
    await t.tap(find.text('Todos'));
    await settle(t);
    expect(find.text('An old chat'), findsNothing);
    expect(find.text('Make the list'), findsOneWidget);
    await t.tap(find.text('Chats'));
    await settle(t);
    await t.fling(find.text('An old chat'), const Offset(-200, 0), 900);
    await settle(t);
    expect(find.text('An old chat'), findsNothing);
    await end(t, pc);
  });

  testWidgets('the menu has its buttons in one width, Settings at the bottom, and no lists', (t) async {
    final pc = await open(t, tab: {...tab(), 'settings': true});
    await t.tap(find.byTooltip('Side panel'));
    await settle(t);
    expect(find.text('An old chat'), findsNothing);
    expect(find.text('Pictures and sounds'), findsNothing);
    Finder button(String text) => find.ancestor(of: find.text(text), matching: find.byType(InkWell)).first;
    final names = ['New chat', 'Search', 'Changes', 'Commands', 'Project settings', 'Settings'];
    expect({for (final n in names) t.getSize(button(n)).width}.length, 1);
    final tops = [for (final n in names) t.getTopLeft(button(n)).dy];
    expect(tops, [...tops]..sort());
    expect(tops.last, greaterThan(t.view.physicalSize.height / t.view.devicePixelRatio - 80));
    await end(t, pc);
  });
}
