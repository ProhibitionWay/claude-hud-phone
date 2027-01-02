import 'package:claude_hud_phone/home.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart' hide Thumb;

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

  testWidgets('the bar at the side goes evenly, however different the items are', (t) async {
    final pc = await open(t);
    fake.hear({'t': 'items', 'first': 0, 'from': 0, 'list': [
      for (var n = 0; n < 60; n++)
        text(n, List.filled(n % 7 == 0 ? 40 : 1, 'line $n').join('\n\n'), n.isEven ? 'user' : 'text'),
    ]});
    await settle(t);
    final bar = t.state<ThumbState>(find.byType(Thumb));
    expect(bar.place(), closeTo(1, 1e-9));
    var last = 1.0, least = 1.0;
    Future<void> go(double step, int steps, void Function(double) look) async {
      final finger = await t.startGesture(t.getCenter(find.byType(Conversation)));
      for (var n = 0; n < steps; n++) {
        await finger.moveBy(Offset(0, step));
        await t.pump(const Duration(milliseconds: 16));
        look(bar.place()!);
      }
      await finger.up();
      await settle(t);
    }

    await go(25, 700, (now) {
      expect(now, lessThanOrEqualTo(last + 1e-9), reason: 'never back');
      expect(last - now, lessThan(0.03), reason: 'never a jump');
      last = least = now;
    });
    expect(least, 0, reason: 'at the first one');
    expect(t.getTopLeft(find.textContaining('line 0', findRichText: true).first).dy, lessThan(200), reason: 'nothing empty above it');
    last = bar.place()!;
    await go(-25, 100, (now) {
      expect(now, greaterThanOrEqualTo(last - 1e-9));
      last = now;
    });
    await end(t, pc);
  });

  testWidgets('older ones come above, and what one reads stays', (t) async {
    final pc = await open(t);
    fake.hear({'t': 'items', 'first': 40, 'from': 40, 'list': [for (var n = 40; n < 80; n++) text(n, 'line $n\n\nmore')]});
    await settle(t);
    await slowly(t, 40, 100);
    final seen = find.text('line 45', findRichText: true).first;
    final before = t.getTopLeft(seen).dy;
    pc.talk.wantsEarlier();
    fake.hear({'t': 'items', 'first': 0, 'from': 0, 'list': [for (var n = 0; n < 80; n++) text(n, 'line $n\n\nmore')]});
    await settle(t);
    expect(t.getTopLeft(find.text('line 45', findRichText: true).first).dy, before);
    await end(t, pc);
  });

  testWidgets('a press on the tab that is open leaves the page alone', (t) async {
    final pc = await open(t);
    fake.hear({'t': 'items', 'first': 0, 'from': 0, 'list': [for (var n = 0; n < 40; n++) text(n, 'line $n\n\nmore')]});
    await settle(t);
    await slowly(t, 8, 60);
    final here = page(t).pixels;
    fake.said.clear();
    await t.tap(find.descendant(of: find.byType(Tabs), matching: find.text('Chat')));
    await settle(t);
    expect((page(t).pixels, fake.said.length), (here, 0));
    await end(t, pc);
  });

  testWidgets('only when every way has failed the owner hears of it', (t) async {
    final pc = await open(t);
    fake.gone();
    await t.pump();
    expect(find.textContaining("can't be reached"), findsNothing);
    expect(find.text('Connecting to the PC…'), findsOneWidget);
    fake.failed(['Same network: no answer', 'Tailscale: not on this device', 'Server: no answer']);
    await t.pump();
    expect(find.textContaining('Server: no answer'), findsOneWidget);
    fake.there();
    await t.pump();
    expect(find.textContaining("can't be reached"), findsNothing);
    await end(t, pc);
  });
}
