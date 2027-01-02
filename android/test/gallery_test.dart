import 'package:claude_hud_phone/items.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

import 'fake.dart';

/// One transparent dot, as a PNG.
const _dot = 'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==';

void main() {
  testWidgets('a swipe to the left opens the pictures, and one is loaded in full only by a tap', (t) async {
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
    List<Json> full() => fake.said.where((v) => v['do'] == 'more' && v['small'] != true).toList();
    await t.fling(find.byType(Scaffold), const Offset(-200, 0), 900);
    await settle(t);
    expect(find.text('meow.wav'), findsOneWidget);
    expect(find.byType(Shown), findsNWidgets(2));
    expect(find.text('Tap a picture at the right'), findsOneWidget);
    expect(full(), isEmpty);
    // The oldest on top, the newest at the bottom.
    Finder tile(String id) => find.byKey(ValueKey('tile $id'));
    expect(t.getCenter(tile('1 picture 0')).dy, lessThan(t.getCenter(tile('3 file 0')).dy));
    await t.tap(tile('2 file 0'));
    await settle(t);
    expect([for (final v in full()) v['item']], [2]);
    expect(find.byType(InteractiveViewer), findsOneWidget);
    expect(find.text('Save'), findsOneWidget);

    // Shut by a swipe back, and what was open is still there, without asking for it again.
    await t.fling(find.byType(InteractiveViewer), const Offset(200, 0), 900);
    await settle(t);
    expect(find.byType(InteractiveViewer), findsNothing);
    await t.fling(find.byType(Scaffold), const Offset(-200, 0), 900);
    await settle(t);
    expect(find.byType(InteractiveViewer), findsOneWidget);
    expect(full().length, 1);
    await end(t, pc);
  });
}
