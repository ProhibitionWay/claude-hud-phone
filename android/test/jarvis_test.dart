import 'package:claude_hud_phone/look.dart';
import 'package:claude_hud_phone/pages.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

import 'fake.dart';

void main() {
  testWidgets('Jarvis is 3D until the owner wants him flat, and only in his theme', (t) async {
    final pc = await connected();
    addTearDown(() => flatJarvis.value = false);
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
    await end(t, pc);
  });
}
