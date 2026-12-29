import 'package:claude_hud_phone/look.dart';
import 'package:claude_hud_phone/pages.dart';
import 'package:claude_hud_phone/parts.dart';
import 'package:flutter_test/flutter_test.dart' hide Fake;
import 'package:material_ui/material_ui.dart';

import 'fake.dart';

void main() {
  testWidgets('the settings of a project are those the PC sends', (t) async {
    final pc = await open(t);
    var assets = 'false', skills = false;
    Json all() => {
      'reading': !skills,
      'groups': [
        {'title': 'PROJECT', 'rows': [
          {'id': 'assets', 'name': 'Let Claude make assets', 'about': 'Pictures', 'value': assets,
            'choices': [{'value': 'true', 'name': 'On'}, {'value': 'false', 'name': 'Off'}]},
          {'id': 'name', 'name': 'Name', 'about': '', 'text': 'Old', 'hint': 'folder'},
        ]},
        {'title': 'SKILLS', 'about': 'cost tokens', 'rows': [
          if (skills) {'id': 'skill:one', 'name': 'one', 'about': 'x', 'value': 'true', 'choices': [{'value': 'true', 'name': 'Yes'}]},
        ]},
      ],
    };
    fake.answers = (v) {
      if (v['do'] == 'set' && v['id'] == 'assets') assets = v['value'];
      if (v['do'] == 'set' && v['id'] == 'name') return const Refused('No such name');
      return const ['settings', 'set'].contains(v['do']) ? all() : null;
    };
    await t.pumpWidget(Dress(skin: Skin(Look.jarvis), child: MaterialApp(theme: Skin(Look.jarvis).theme, home: ProjectSettings(pc))));
    await t.pump();
    await t.pump();
    Press press(String text) => t.widget(find.widgetWithText(Press, text));
    expect((press('On').on, press('Off').on), (false, true));
    await t.tap(find.widgetWithText(Press, 'On'));
    await t.pump();
    await t.pump();
    expect((press('On').on, press('Off').on), (true, false));
    expect(fake.said.where((v) => v['do'] == 'set').single, allOf(containsPair('id', 'assets'), containsPair('value', 'true')));

    // The skills come later, and only the first request has the PC look for them.
    skills = true;
    await t.pump(const Duration(seconds: 1));
    await t.pump();
    expect(find.text('one'), findsOneWidget);
    expect(fake.said.where((v) => v['look'] == true).length, 1);

    fake.hear({'t': 'tab', 'key': 1, 'set': {'name': 'Other'}});
    await t.pump();
    expect(find.text('Settings of Other'), findsOneWidget);
    expect(press('Save').go, isNull);
    await t.enterText(find.byType(TextField), 'New');
    await t.pump();
    await t.tap(find.widgetWithText(Press, 'Save'));
    await t.pump();
    await t.pump(const Duration(milliseconds: 300));
    expect(find.text('No such name'), findsOneWidget);
    pc.hangUp();
    await t.pumpWidget(const SizedBox());
    await t.pump(const Duration(minutes: 2));
  });
}
