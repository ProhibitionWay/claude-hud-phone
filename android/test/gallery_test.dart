import 'package:claude_hud_phone/items.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

import 'fake.dart';

/// One transparent dot, as a PNG.
const _dot = 'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==';

void main() {
  testWidgets('the gallery has all pictures and sounds, and a swipe goes to the next picture', (t) async {
    final pc = await open(t);
    fake.answers = (what) => switch (what['do']) {
      'assets' => [
        {'item': 1, 'what': 'picture', 'nth': 0},
        {'item': 2, 'what': 'file', 'nth': 0, 'name': 'cat.png', 'sound': false},
        {'item': 3, 'what': 'file', 'nth': 0, 'name': 'meow.wav', 'sound': true},
      ],
      'more' => {'name': 'cat.png', 'data': _dot},
      _ => null,
    };
    Navigator.of(t.element(find.byType(Scaffold).first)).push(MaterialPageRoute<void>(builder: (_) => Gallery(pc)));
    await settle(t);
    expect(find.text('meow.wav'), findsOneWidget);
    expect(find.byType(Shown), findsNWidgets(2));
    // The newest first: the named one.
    await t.tapAt(t.getCenter(find.byType(Shown).first));
    await settle(t);
    expect(find.text('1 of 2  cat.png'), findsOneWidget);
    await t.fling(find.byType(PageView), const Offset(-300, 0), 1000);
    await settle(t);
    expect(find.text('2 of 2'), findsOneWidget);
    await end(t, pc);
  });
}
