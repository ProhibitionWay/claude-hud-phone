import 'package:claude_hud_phone/home.dart';
import 'package:claude_hud_phone/line.dart';
import 'package:claude_hud_phone/look.dart';
import 'package:claude_hud_phone/pc.dart';
import 'package:claude_hud_phone/store.dart';
import 'dart:async';

import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

export 'package:claude_hud_phone/pc.dart';

/// The PC, as far as a test needs it.
class Fake implements Talks {
  Fake(this._news);
  final void Function(Json) _news;
  final said = <Json>[];

  /// What it answers; null: yes. A `Refused`: no.
  Object? Function(Json) answers = (_) => null;

  void hear(Json what) => _news({'t': 'heard', 'what': what});
  void there() => _news({'t': 'there'});
  void gone() => _news({'t': 'gone'});
  void failed(List<String> tried) => _news({'t': 'failed', 'why': '', 'tried': tried});
  void number(String number, Json peer) => _news({'t': 'number', 'number': number, 'peer': peer});

  /// Comes together with the answer to `see`.
  var atOnce = <Json>[];

  @override
  bool say(Json what) {
    said.add(what);
    scheduleMicrotask(() {
      final a = answers(what);
      hear({'t': 'answer', 'n': what['n'], if (a is Refused) 'error': a.why else 'v': a});
      if (what['do'] == 'see') atOnce.forEach(hear);
    });
    return true;
  }

  @override
  void end() {}
}

late Fake fake;

Json hub([List<Json>? tabs]) => {
  'tabs': tabs ?? [{'key': 1, 'name': 'Chat', 'sign': 'quiet', 'admin': false, 'chat': true, 'questions': 0}],
  'look': 'jarvis',
  'version': '0.83.0',
  'pc': 'PC',
};

Future<Pc> connected([List<Json>? tabs]) async {
  final store = MemoryStore();
  await store.write('peer', '{"address":"x"}');
  final pc = Pc(store, line: (_, hear) => fake = Fake(hear));
  await pc.load();
  pc.call();
  fake.there();
  fake.hear({'t': 'hub', 'set': hub(tabs)});
  return pc;
}

/// The app with one tab on screen.
Future<Pc> open(WidgetTester t, {Look look = Look.jarvis, Json tab = const {}}) async {
  t.view.physicalSize = const Size(1080, 2400);
  t.view.devicePixelRatio = 2.625;
  addTearDown(t.view.reset);
  final pc = await connected();
  final skin = Skin(look);
  await t.pumpWidget(Dress(skin: skin, child: MaterialApp(theme: skin.theme, home: Home(pc))));
  await t.pump(const Duration(milliseconds: 10));
  fake.hear({'t': 'tab', 'key': 1, 'set': {'name': 'Chat', ...tab}});
  await t.pump();
  return pc;
}

/// Figures move for ever, so not `pumpAndSettle`.
Future<void> settle(WidgetTester t) async {
  for (var n = 0; n < 20; n++) {
    await t.pump(const Duration(milliseconds: 50));
  }
}

Future<void> end(WidgetTester t, Pc pc) async {
  await t.pumpWidget(const SizedBox());
  pc.hangUp();
  await t.pump(const Duration(seconds: 100));
}
