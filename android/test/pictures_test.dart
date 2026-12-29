import 'package:claude_hud_phone/items.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

import 'fake.dart';

/// 60 x 40, blue.
const _dot = 'iVBORw0KGgoAAAANSUhEUgAAADwAAAAoCAIAAAAt2Q6oAAAAO0lEQVR42u3OQQkAAAgEsItiZCMaxRQ+hMECLNXzTqSlpaWlpaWlpaWlpaWlpaWlpaWlpaWlpaWlpS8tj6Cm09RDAIkAAAAASUVORK5CYII=';

void main() {
  testWidgets('pictures come small, and all of one only after a tap', (t) async {
    final pc = await open(t);
    fake.answers = (v) => v['do'] == 'more' ? {'data': _dot} : null;
    fake.hear({'t': 'items', 'first': 0, 'from': 0, 'list': [
      {'i': 0, 'k': 'user', 'text': 'look', 'pictures': 2},
    ]});
    await settle(t);
    List<Json> asked() => fake.said.where((v) => v['do'] == 'more').toList();
    expect([for (final v in asked()) (v['nth'], v['small'])], [(0, true), (1, true)]);
    final numbers = [for (final v in fake.said) v['n']];
    expect(numbers.toSet().length, numbers.length, reason: 'each request has its own number');
    expect(find.descendant(of: find.byType(Shown), matching: find.byType(Image)), findsNWidgets(2));

    // Pictures are decoded in real time.
    await t.runAsync(() => precacheImage(t.widget<Image>(find.byType(Image).last).image, t.element(find.byType(Image).last)));
    await t.pump();
    await t.tap(find.byType(Shown).last);
    await settle(t);
    expect(asked().length, 3);
    expect((asked().last['nth'], asked().last['small']), (1, null));
    expect(find.text('Save'), findsOneWidget);
    await end(t, pc);
  });

  testWidgets('a picture that did not come can be asked for again', (t) async {
    final pc = await open(t);
    fake.answers = (v) => v['do'] == 'more' ? const Refused('Not now') : null;
    fake.hear({'t': 'items', 'first': 0, 'from': 0, 'list': [
      {'i': 7, 'k': 'user', 'text': 'look', 'pictures': 1},
    ]});
    await settle(t);
    fake.answers = (v) => v['do'] == 'more' ? {'data': _dot} : null;
    await t.tap(find.textContaining('Tap to try again'));
    await settle(t);
    expect(find.descendant(of: find.byType(Shown), matching: find.byType(Image)), findsOneWidget);
    await end(t, pc);
  });
}
