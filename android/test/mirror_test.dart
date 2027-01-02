import 'package:claude_hud_phone/pages.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

import 'fake.dart';

/// What the PC has and the phone shows too.
void main() {
  testWidgets('each chat of a project has a tab, and a tap on one changes the PC over to it', (t) async {
    final pc = await open(t);
    fake.hear({'t': 'hub', 'set': hub([
      {'key': 1, 'name': 'Game', 'sign': 'working', 'admin': false, 'chat': false, 'questions': 0, 'chats': [
        {'at': 1, 'on': true, 'title': 'Sound', 'sign': 'working', 'questions': 0},
        {'at': 2, 'on': false, 'title': 'Menu', 'sign': 'asks', 'questions': 0},
      ]},
    ])});
    await settle(t);
    expect(find.text('Game · Sound'), findsOneWidget);
    await t.tap(find.text('Game · Menu'));
    await settle(t);
    expect(fake.said.where((w) => w['do'] == 'unpark').single['at'], 2);

    await t.longPress(find.text('Game · Menu'));
    await settle(t);
    await t.tap(find.text('New chat in a new tab'));
    await settle(t);
    expect(fake.said.any((w) => w['do'] == 'new_tab'), isTrue);
    await end(t, pc);
  });

  testWidgets('a sorted TODO list has its three sections, and a group button means that section', (t) async {
    Json item(String title, int line, String age) =>
        {'title': title, 'whole': title, 'file': 'a.md', 'line': line, 'waits': false, 'age': age};
    final pc = await open(t, tab: {
      'todos_sorted': true,
      'todos': <Json>[
        {'name': 'Sound', 'items': [item('One', 1, 'fresh'), item('Two', 2, 'fresh'), item('Three', 3, 'old')]},
      ],
    });
    await t.fling(find.byType(Scaffold), const Offset(200, 0), 900);
    await settle(t);
    await t.tap(find.text('Todos'));
    await settle(t);
    expect(find.text('Fresh TODOs  ·  2'), findsOneWidget);
    expect(find.text('Expired TODOs  ·  0'), findsOneWidget);
    expect(find.text('Old TODOs  ·  1'), findsOneWidget);
    await t.tap(find.text('Sound (2)'));
    await settle(t);
    await t.tap(find.text('Do').first);
    await settle(t);
    final said = fake.said.lastWhere((w) => w['do'] == 'todo');
    expect((said['group'], said['age'], said['tidy']), ('Sound', 'fresh', false));
    await t.tap(find.text('Qidy').first);
    await settle(t);
    final quick = fake.said.lastWhere((w) => w['do'] == 'todo');
    expect((quick['tidy'], quick['quick']), (true, true));
    await end(t, pc);
  });

  testWidgets("What's new shows the notes until they are dismissed on the phone", (t) async {
    final pc = await open(t);
    fake.hear({'t': 'hub', 'set': {...hub(), 'news': [
      {'number': 26, 'title': 'A new thing', 'text': 'What it does.'},
    ]}});
    await settle(t);
    await t.tap(find.byTooltip('Side panel'));
    await settle(t);
    expect(find.text('A new thing'), findsOneWidget);
    await t.tap(find.text('Dismiss'));
    await settle(t);
    expect(find.text('A new thing'), findsNothing);
    expect(await pc.store.read('news'), '26');
    await end(t, pc);
  });

  testWidgets('the buttons with a warning have it, and AC-AutoPilot asks first', (t) async {
    final pc = await open(t, tab: {
      'auto': 'off',
      'autos': <Json>[
        {'key': 'off', 'name': 'Off', 'about': ''},
        {'key': 'compact', 'name': 'AC-SingleTask', 'about': ''},
        {'key': 'run', 'name': 'AC-AutoRun', 'about': ''},
        {'key': 'pilot', 'name': 'AC-AutoPilot', 'about': ''},
      ],
    });
    expect(find.text('Never Stops!'), findsOneWidget);
    expect(find.text('Stops After Task!'), findsOneWidget);
    expect(find.text('Stops When Done!'), findsOneWidget);
    expect(find.text('Burns Tokens!'), findsOneWidget);
    await t.ensureVisible(find.text('AC-AutoPilot'));
    await settle(t);
    await t.tap(find.text('AC-AutoPilot'));
    await settle(t);
    expect(find.text('Are you sure?'), findsOneWidget);
    expect(fake.said.any((w) => w['do'] == 'auto'), isFalse);
    await t.tap(find.text('Yes, turn it on'));
    await settle(t);
    expect(fake.said.lastWhere((w) => w['do'] == 'auto')['value'], 'pilot');
    await end(t, pc);
  });

  testWidgets('"When idle" is switched on the phone for the PC, with its warning', (t) async {
    final pc = await open(t, tab: {'idle_send': true});
    Navigator.of(t.element(find.byType(Scaffold).first)).push(MaterialPageRoute<void>(builder: (_) => Settings(pc)));
    await settle(t);
    await t.scrollUntilVisible(find.text('Send "When idle"'), 200, scrollable: find.byType(Scrollable).last);
    expect(find.textContaining('interrupts Claude'), findsOneWidget);
    // The first "Off" after it is its own.
    final off = find.descendant(of: find.ancestor(of: find.text('Send "When idle"'), matching: find.byType(Wrap)).first, matching: find.text('Off'));
    await t.tap(off);
    await settle(t);
    expect(fake.said.lastWhere((w) => w['do'] == 'idle_send')['on'], false);
    await end(t, pc);
  });
}
