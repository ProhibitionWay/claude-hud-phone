import 'package:claude_hud_phone/main.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart' hide Fake;
import 'package:material_ui/material_ui.dart';

import 'fake.dart';

Json tab(int key, String sign, [int questions = 0]) =>
    {'key': key, 'name': 'Tab $key', 'sign': sign, 'admin': false, 'chat': false, 'questions': questions};

void main() {
  late List<MethodCall> calls;
  const channel = MethodChannel('claude_hud/background');

  Future<Pc> app(WidgetTester t, {bool allowed = true}) async {
    calls = [];
    t.binding.defaultBinaryMessenger.setMockMethodCallHandler(channel, (call) async {
      calls.add(call);
      return switch (call.method) { 'ask' => allowed, 'start' => true, _ => null };
    });
    addTearDown(() => t.binding.defaultBinaryMessenger.setMockMethodCallHandler(channel, null));
    t.view.physicalSize = const Size(1080, 2400);
    t.view.devicePixelRatio = 2.625;
    addTearDown(t.view.reset);
    final pc = await connected([tab(1, 'quiet'), tab(2, 'working', 1)]);
    pc.lock.value = false;
    pc.hangUp();
    await t.pumpWidget(App(pc, ask: () async => true));
    fake.there();
    fake.hear({'t': 'hub', 'set': hub([tab(1, 'quiet'), tab(2, 'working', 1)])});
    await t.pump(const Duration(milliseconds: 50));
    return pc;
  }

  void go(WidgetTester t, List<AppLifecycleState> all) => all.forEach(t.binding.handleAppLifecycleStateChanged);
  void leave(WidgetTester t) => go(t, [AppLifecycleState.inactive, AppLifecycleState.hidden, AppLifecycleState.paused]);
  void come(WidgetTester t) => go(t, [AppLifecycleState.hidden, AppLifecycleState.inactive, AppLifecycleState.resumed]);
  void tabs(List<Json> all) => fake.hear({'t': 'hub', 'set': {'tabs': all}});
  List<Object?> told() => [for (final c in calls) if (c.method == 'tell') c.arguments['text']];

  Future<void> end(WidgetTester t, Pc pc) async {
    if (t.binding.lifecycleState != AppLifecycleState.resumed) come(t);
    pc.hangUp();
    await t.pumpWidget(const SizedBox());
    await t.pump(const Duration(minutes: 3));
  }

  testWidgets('leaving the app lets go of the message field, so no room stays for a keyboard', (t) async {
    final pc = await app(t);
    await t.pump(const Duration(seconds: 1));
    await t.tap(find.byType(TextField).first);
    await t.pump(const Duration(seconds: 1));
    expect(t.testTextInput.isVisible, isTrue);
    go(t, [AppLifecycleState.inactive]);
    await t.pump(const Duration(seconds: 1));
    expect(t.testTextInput.isVisible, isFalse);
    go(t, [AppLifecycleState.resumed]);
    await end(t, pc);
  });

  testWidgets('in the background the line stays, and a question is told once', (t) async {
    final pc = await app(t);
    expect((pc.stay.value, await pc.store.read('stay')), (true, 'on'), reason: 'asked at the first connection');
    leave(t);
    await t.pump(const Duration(minutes: 2));
    expect(calls.where((c) => c.method == 'start').length, 1);
    expect(pc.reach.value, Reach.there);
    expect(fake.said.last, containsPair('key', null), reason: 'nothing of the conversation while nobody looks');

    tabs([tab(1, 'asks'), tab(2, 'working', 1)]);
    tabs([tab(1, 'asks'), tab(2, 'working', 1)]);
    await t.pump();
    expect(told(), ['Claude has a question for you']);
    // Answered at the PC, and then the next one.
    tabs([tab(1, 'working'), tab(2, 'working', 1)]);
    await t.pump();
    expect(calls.last.method, 'clear');
    tabs([tab(1, 'asks'), tab(2, 'working', 1)]);
    await t.pump();
    expect(told().length, 2);

    // Saved ones only when Claude has stopped for good, and none that was known before.
    tabs([tab(1, 'asks'), tab(2, 'done', 1)]);
    await t.pump(const Duration(seconds: 6));
    expect(told().length, 2);
    tabs([tab(1, 'asks'), tab(2, 'done', 2)]);
    await t.pump(const Duration(seconds: 1));
    tabs([tab(1, 'asks'), tab(2, 'working', 2)]);
    await t.pump(const Duration(seconds: 6));
    expect(told().length, 2);
    tabs([tab(1, 'asks'), tab(2, 'done', 2)]);
    await t.pump(const Duration(seconds: 6));
    expect(told().last, '2 questions wait for you');

    // The notification is tapped.
    t.binding.defaultBinaryMessenger.handlePlatformMessage(
        channel.name, channel.codec.encodeMethodCall(const MethodCall('open', 2)), (_) {});
    come(t);
    await t.pump(const Duration(milliseconds: 50));
    expect((pc.key.value, fake.said.last['key']), (2, 2));
    expect(calls.map((c) => c.method), containsAllInOrder(['tell', 'stop', 'clear']));
    calls.clear();
    tabs([tab(1, 'quiet'), tab(2, 'asks')]);
    await t.pump(const Duration(seconds: 6));
    expect(told(), isEmpty, reason: 'the app is on screen');
    await end(t, pc);
  });

  testWidgets('it calls again now and then while the PC is off', (t) async {
    final pc = await app(t);
    leave(t);
    await t.pump(const Duration(minutes: 2));
    final before = fake;
    fake.gone();
    fake.failed(['Server: off']);
    await t.pump(const Duration(seconds: 90));
    expect(calls.last.arguments['text'], "PC can't be reached");
    expect(fake, before);
    await t.pump(const Duration(seconds: 40));
    expect(fake, isNot(before));
    fake.there();
    fake.hear({'t': 'hub', 'set': hub([tab(1, 'asks')])});
    await t.pump();
    expect(told(), ['Claude has a question for you']);
    expect(fake.said, isEmpty, reason: 'it still rests');
    await end(t, pc);
  });

  testWidgets('without the yes of Android it is as before', (t) async {
    final pc = await app(t, allowed: false);
    expect(pc.stay.value, false);
    leave(t);
    await t.pump(const Duration(minutes: 2));
    expect(pc.reach.value, Reach.gone);
    expect(calls.where((c) => c.method == 'start'), isEmpty);
    await end(t, pc);
  });
}
