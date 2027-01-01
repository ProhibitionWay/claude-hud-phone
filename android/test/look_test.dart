import 'dart:ui' as ui;

import 'package:claude_hud_phone/look.dart';
import 'package:claude_hud_phone/main.dart';
import 'package:claude_hud_phone/parts.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

import 'fake.dart';

const _all = ValueKey('all');

Future<Uint8List> picture(WidgetTester t) async => (await t.runAsync(() async {
  final image = await t.renderObject<RenderRepaintBoundary>(find.byKey(_all)).toImage();
  final data = await image.toByteData(format: ui.ImageByteFormat.rawRgba);
  image.dispose();
  return data!.buffer.asUint8List();
}))!;

/// The whole app with a conversation in which there is something of each kind.
Future<Pc> app(WidgetTester t, Look look) async {
  t.view.physicalSize = const Size(1080, 2400);
  t.view.devicePixelRatio = 2.625;
  addTearDown(t.view.reset);
  final pc = await connected();
  // In 3D his rings, and her hair, are where their way so far has brought them, so no two pictures of them are the same.
  flatJarvis.value = flatCyber.value = true;
  addTearDown(() => flatJarvis.value = flatCyber.value = false);
  pc.wear(look);
  fake.answers = (v) => v['do'] == 'projects' ? <Json>[] : null;
  await t.pumpWidget(RepaintBoundary(key: _all, child: App(pc, ask: () async => true)));
  await t.pump(const Duration(milliseconds: 10));
  fake.hear({'t': 'hub', 'set': hub([
    {'key': 1, 'name': 'Chat', 'sign': 'working', 'questions': 1},
    {'key': 2, 'name': 'Two', 'sign': 'asks'},
    {'key': 3, 'name': 'Three', 'sign': 'done', 'admin': true},
    {'key': 4, 'name': 'Four', 'sign': 'shell'},
  ])});
  fake.hear({'t': 'tab', 'key': 1, 'set': {
    'name': 'Chat', 'mood': 'Thinking', 'mood_tone': 'accent', 'busy': true, 'detail': 'Thinking',
    'tasks': [{'id': 'a', 'about': 'a long build'}],
    'questions': ['Which one?'],
    'waiting': [{'uuid': 'u', 'text': 'and this', 'edit': true}],
    'timed': [{'id': 1, 'text': 'later', 'when': 'at 7'}],
  }});
  fake.hear({'t': 'items', 'first': 0, 'from': 0, 'list': [
    for (var n = 0; n < 60; n += 6) ...[
      {'i': n, 'k': 'user', 'text': 'a question that is long enough for more than one line on a phone, number $n'},
      {'i': n + 1, 'k': 'thinking', 'text': 'hm'},
      {'i': n + 2, 'k': 'tool', 'u': n, 'name': 'Bash', 'about': 'Lists files', 'command': 'ls', 'outcome': 'Good'},
      {'i': n + 3, 'k': 'tool', 'u': n, 'name': 'Read', 'about': 'a.txt', 'outcome': 'Good'},
      {'i': n + 4, 'k': 'tool', 'name': 'Bash', 'about': 'Builds it', 'command': 'cargo build', 'outcome': 'Running'},
      {'i': n + 5, 'k': 'text', 'text': '# Head\n\nwords and `code`\n\n- one\n- two\n\n```\nlet a = 1;\n```\n\n| a | b |\n|---|---|\n| 1 | 2 |'},
    ],
  ]});
  await settle(t);
  return pc;
}

/// What one does before the change, and after it.
typedef Way = Future<void> Function(WidgetTester t, Pc pc);

Future<void> _stay(WidgetTester t, Pc pc) async {}
Future<void> _panel(WidgetTester t, Pc pc) async {
  await t.tap(find.byTooltip('Side panel'));
  await settle(t);
}

Future<void> _settings(WidgetTester t, Pc pc) async {
  await _panel(t, pc);
  await t.tap(find.text('Settings'));
  await settle(t);
}

Future<void> _back(WidgetTester t, Pc pc) async {
  await t.binding.handlePopRoute();
  await settle(t);
}

final _ways = <String, (Way, Way)>{
  'the conversation': (_stay, _stay),
  'the side panel': (_panel, _stay),
  'the settings': (_settings, _stay),
  'the settings, and back': (_settings, _back),
  'a new tab': ((t, pc) async {
    pc.see(null);
    await settle(t);
  }, _stay),
};

void main() {
  for (final MapEntry(key: name, value: (before, after)) in _ways.entries) {
    testWidgets('a change of the theme looks as if it had always been on: $name', (t) async {
      final wrong = <String>[];
      for (final to in Look.values) {
        Uint8List? right;
        // First without a change.
        for (final from in [to, ...Look.values.where((l) => l != to)]) {
          final pc = await app(t, from);
          await before(t, pc);
          pc.wear(to);
          for (var n = 0; n < 30; n++) {
            await t.pump(const Duration(milliseconds: 16));
            final e = t.takeException();
            if (e != null) wrong.add('${from.name} to ${to.name}, picture $n: ${'$e'.split('\n').first}');
          }
          await after(t, pc);
          await settle(t);
          await settle(t);
          final now = await picture(t);
          right ??= now;
          var other = 0;
          for (var i = 0; i < now.length; i += 4) {
            if (now[i] != right[i] || now[i + 1] != right[i + 1] || now[i + 2] != right[i + 2]) other++;
          }
          if (other > 0) {
            wrong.add('${from.name} to ${to.name}: $other pixels differ');
          }
          await end(t, pc);
        }
      }
      expect(wrong, isEmpty);
    });
  }

  testWidgets('a tap in the settings changes the theme at once, and no choice moves', (t) async {
    final pc = await app(t, Look.jarvis);
    await _settings(t, pc);
    Map<Look, Rect> places() => {for (final l in Look.values) l: t.getRect(find.widgetWithText(Press, l.title))};
    final right = <Look, Uint8List>{};
    final there = places();
    for (final to in [for (final a in Look.values) for (final b in Look.values) if (a != b) ...[a, b]]) {
      await t.tap(find.widgetWithText(Press, to.title));
      await t.pump();
      final first = await picture(t);
      await settle(t);
      expect(pc.look.value, to);
      expect(listEquals(first, right[to] ??= await picture(t)), true, reason: 'the first picture of ${to.name} is the last one');
      for (final l in Look.values) {
        expect((places()[l]!.topLeft - there[l]!.topLeft).distance, lessThan(8), reason: '${l.title} in ${to.name}');
        expect(places()[l]!.size, there[l]!.size);
      }
    }
    await end(t, pc);
  });
}
