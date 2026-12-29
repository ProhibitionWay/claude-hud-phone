import 'package:claude_hud_phone/home.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

import 'fake.dart';

Json text(int i, String text, [String k = 'text']) => {'i': i, 'k': k, 'text': text};

ScrollPosition page(WidgetTester t) =>
    t.state<ScrollableState>(find.descendant(of: find.byType(Conversation), matching: find.byType(Scrollable)).first).position;

/// A finger that moves a little with each picture, as a real one does.
Future<void> slowly(WidgetTester t, double step, int steps, {void Function(int)? meanwhile}) async {
  final finger = await t.startGesture(t.getCenter(find.byType(Conversation)));
  for (var n = 0; n < steps; n++) {
    await finger.moveBy(Offset(0, step));
    meanwhile?.call(n);
    await t.pump(const Duration(milliseconds: 16));
  }
  await finger.up();
  await settle(t);
}

void main() {
  for (final busy in [false, true]) {
    testWidgets('a slow finger scrolls up${busy ? ', also while Claude writes' : ''}, and down to the end again', (t) async {
      final pc = await open(t);
      fake.hear({'t': 'items', 'first': 0, 'from': 0, 'list': [
        for (var n = 0; n < 40; n++) text(n, 'line $n\n\nmore', n.isEven ? 'user' : 'text'),
      ]});
      await settle(t);
      expect(page(t).pixels, page(t).maxScrollExtent);
      var said = '';
      await slowly(t, 4, 100, meanwhile: busy ? (n) => fake.hear({'t': 'live', 'text': said += 'word $n\n\n', 'thinking': ''}) : null);
      final here = page(t).pixels;
      expect(page(t).maxScrollExtent - here, greaterThan(300));
      if (busy) fake.hear({'t': 'live', 'text': '$said more', 'thinking': ''});
      await settle(t);
      expect(page(t).pixels, here, reason: 'who reads above is left alone');
      await slowly(t, -30, 200);
      fake.hear({'t': 'live', 'text': '$said\n\nand\n\nmore\n\nlines', 'thinking': ''});
      await settle(t);
      expect(page(t).pixels, page(t).maxScrollExtent, reason: 'at the end it follows again');
      await end(t, pc);
    });
  }
}
