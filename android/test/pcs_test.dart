import 'dart:convert';

import 'package:claude_hud_phone/store.dart';
import 'package:flutter_test/flutter_test.dart' hide Fake;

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

  test('a phone without a PC', () async {
    final pc = Pc(MemoryStore(), line: (_, hear) => fake = Fake(hear));
    await pc.load();
    expect(pc.paired.value, false);
  });
}
