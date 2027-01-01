import 'package:claude_hud_phone/look.dart';
import 'package:claude_hud_phone/pages.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

import 'fake.dart';

void main() {
  testWidgets('Jarvis is 3D until the owner wants him flat, and only in his theme', (t) async {
    final pc = await connected();
    addTearDown(() => flatJarvis.value = flatClawd.value = flatCyber.value = false);
    Future<void> show() async {
      await t.pumpWidget(ValueListenableBuilder(
        valueListenable: pc.look,
        builder: (_, look, _) => Dress(skin: Skin(look), child: MaterialApp(theme: Skin(look).theme, home: Settings(pc))),
      ));
      await t.pump();
    }

    await show();
    expect(flatJarvis.value, false);
    await t.tap(find.text('Jarvis in 2D'));
    await t.pump();
    expect((flatJarvis.value, await pc.store.read('jarvis')), (true, 'flat'));
    await t.tap(find.text('Jarvis in 3D'));
    expect((flatJarvis.value, await pc.store.read('jarvis')), (false, null));
    pc.wear(Look.night);
    await settle(t);
    expect(find.text('Jarvis in 2D'), findsNothing);
    expect(find.text('Clawd in 2D'), findsNothing);
    await t.tap(find.text('Cyber in 2D'));
    await t.pump();
    expect((flatCyber.value, await pc.store.read('cyber')), (true, 'flat'));
    await t.tap(find.text('Cyber in 3D'));
    expect((flatCyber.value, await pc.store.read('cyber')), (false, null));
    pc.wear(Look.terminal);
    await settle(t);
    expect(find.text('Cyber in 2D'), findsNothing);
    await t.tap(find.text('Clawd in 2D'));
    await t.pump();
    expect((flatClawd.value, await pc.store.read('clawd'), flatJarvis.value), (true, 'flat', false));
    await t.tap(find.text('Clawd in 3D'));
    expect((flatClawd.value, await pc.store.read('clawd')), (false, null));
    await end(t, pc);
  });

  testWidgets('without the PC the side panel does not say what it said last', (t) async {
    final pc = await open(t, tab: {'mood': 'Thinking', 'mood_name': 'Thinking', 'more': '12 s'});
    await t.tap(find.byTooltip('Side panel'));
    await settle(t);
    expect((find.text('Thinking').evaluate().length, find.text('12 s').evaluate().length), (1, 1));
    fake.gone();
    await t.pump();
    expect(find.text('Thinking'), findsNothing);
    expect(find.text('12 s'), findsNothing);
    expect(find.text('Not connected').evaluate().length + find.text('Connecting').evaluate().length, 1);
    await end(t, pc);
  });

  testWidgets('Jarvis comes to rest before he stands still', (t) async {
    Future<void> show(String mood) => t.pumpWidget(Dress(skin: Skin(Look.jarvis), child: Figure(mood: mood, size: 104)));
    await show('Thinking');
    await t.pump(const Duration(seconds: 2));
    await show('Offline');
    await t.pump(const Duration(milliseconds: 700));
    expect(t.binding.transientCallbackCount, 1, reason: 'still on his way');
    await t.pump(const Duration(seconds: 1));
    await t.pump();
    expect(t.binding.transientCallbackCount, 0, reason: 'off, nothing moves');
    await show('Idle');
    await t.pump(const Duration(milliseconds: 100));
    expect(t.binding.transientCallbackCount, 1);
    await t.pumpWidget(const SizedBox());
  });
}
