import 'dart:convert';

import 'package:claude_hud_phone/store.dart';
import 'package:claude_hud_phone/look.dart';
import 'package:claude_hud_phone/pages.dart';
import 'package:flutter_test/flutter_test.dart' hide Fake;
import 'package:material_ui/material_ui.dart';

import 'fake.dart';

void main() {
  test('several PCs: one is used, all are kept, and nothing of one is shown for another', () async {
    final pc = await connected();
    final first = fake;
    expect(await pc.store.read('peer'), isNull, reason: 'moved over from the version with one');
    expect(pc.name, 'PC');
    pc.drafts[1] = Draft()..set('for the first');

    await pc.meet({'address': 'y'});
    final second = fake;
    expect(second, isNot(first));
    expect((pc.hub.all.length, pc.drafts.length, pc.key.value), (0, 0, null));
    first.hear({'t': 'hub', 'set': {...hub(), 'pc': 'wrong'}});
    expect(pc.hub.all, isEmpty, reason: 'of the one before');
    second.there();
    second.hear({'t': 'hello', 'address': 'z'});
    second.hear({'t': 'hub', 'set': {...hub(), 'pc': 'Another'}});
    expect(pc.pcs.value.map((p) => p.name), ['PC', 'Another']);

    // As it was, after the app was closed.
    final kept = Pc(pc.store, line: (_, hear) => fake = Fake(hear));
    await kept.load();
    expect((kept.paired.value, kept.name, kept.now!.peer['address']), (true, 'Another', 'z'));
    await kept.turnTo(kept.pcs.value.first);
    expect(jsonDecode((await kept.store.read('pcs'))!)['now'], 0);
    await kept.forget(kept.now!);
    expect((kept.name, kept.pcs.value.length, kept.paired.value), ('Another', 1, true));
    await kept.forget(kept.now!);
    expect((kept.paired.value, await kept.store.read('pcs')), (false, null));
    pc.hangUp();
    kept.hangUp();
  });

  test('a message that comes back is in the field, before the rest is gone, with its pictures', () async {
    final pc = await connected();
    pc.see(1);
    await Future<void>.delayed(Duration.zero);
    pc.draft.set('begun');
    fake.hear({'t': 'back', 'text': 'again', 'pictures': ['aGk=']});
    expect((pc.draft.text, pc.draft.pictures.single.length), ('begun again', 2));
    pc.hangUp();
  });

  test('a phone without a PC', () async {
    final pc = Pc(MemoryStore(), line: (_, hear) => fake = Fake(hear));
    await pc.load();
    expect(pc.paired.value, false);
  });

  for (final before in [true, false]) {
    testWidgets('leaving the app while it is added breaks nothing: ${before ? 'before' : 'after'} the yes', (t) async {
      t.view.physicalSize = const Size(1080, 2400);
      t.view.devicePixelRatio = 2.625;
      addTearDown(t.view.reset);
      final pc = Pc(MemoryStore(), line: (_, hear) => fake = Fake(hear));
      final calls = <Json>[];
      final skin = Skin(Look.jarvis);
      await t.pumpWidget(Dress(skin: skin, child: MaterialApp(theme: skin.theme, home: Pairing(pc, line: (what, hear) {
        calls.add(what);
        return fake = Fake(hear);
      }))));
      await t.enterText(find.byType(EditableText).first, 'CODE');
      await t.pump();
      await t.tap(find.text('Go on'));
      await t.pump();
      fake.number('111 222 333 444', {'address': 'x'});
      await t.pump();
      if (before) fake.gone();
      await t.pump();
      expect(find.text('111 222 333 444'), findsOneWidget);
      await t.tap(find.text('Yes, the same'));
      await t.pump();
      if (!before) fake.gone();
      await t.pump();
      expect(find.text('111 222 333 444'), findsOneWidget);
      expect(calls.last, {'peer': {'address': 'x'}});
      expect(pc.paired.value, false);
      fake.there();
      await t.pump();
      expect((pc.paired.value, calls.length), (true, 2));
      await end(t, pc);
    });
  }
}
