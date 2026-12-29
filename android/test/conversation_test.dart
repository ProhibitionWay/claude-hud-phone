import 'package:claude_hud_phone/home.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

import 'fake.dart';

Json text(int i, String text, [String k = 'text']) => {'i': i, 'k': k, 'text': text};
Json items(int from, List<Json> list, {int first = 0}) => {'t': 'items', 'first': first, 'from': from, 'list': list};

void main() {
  testWidgets('the page stays at the end while Claude writes', (t) async {
    final pc = await open(t);
    fake.hear(items(0, [text(0, 'a question', 'user')]));
    await t.pump();
    final long = List.generate(12, (n) => 'line $n of the answer').join('\n\n');
    fake.hear({'t': 'live', 'text': 'line 0', 'thinking': ''});
    await t.pump();
    await t.pump();
    fake.hear({'t': 'live', 'text': long, 'thinking': ''});
    await t.pump();
    await t.pump();
    fake.hear({'t': 'live', 'text': '', 'thinking': ''});
    fake.hear(items(1, [text(1, long)]));
    fake.hear({'t': 'tab', 'key': 1, 'set': {'busy': false, 'worked': 7}});
    await settle(t);
    final page = t.state<ScrollableState>(find.descendant(of: find.byType(Conversation), matching: find.byType(Scrollable)).first);
    expect(page.position.pixels, page.position.maxScrollExtent);
    expect(page.position.maxScrollExtent, greaterThan(200));
    await end(t, pc);
  });

  testWidgets('what comes together with the tab is not lost', (t) async {
    final pc = await connected([
      {'key': 1, 'name': 'One', 'sign': 'quiet'},
      {'key': 2, 'name': 'Two', 'sign': 'quiet'},
    ]);
    await t.pump();
    fake.atOnce = [
      {'t': 'tab', 'key': 2, 'set': {'name': 'Two'}},
      items(0, [text(0, 'hello', 'user')]),
    ];
    pc.see(2);
    // Still of the tab before.
    fake.hear(items(0, [text(0, 'old', 'user')]));
    await t.pump();
    expect(pc.tab['name'], 'Two');
    expect(pc.talk.items.single['text'], 'hello');
    await end(t, pc);
  });

  testWidgets('a finger leaves the end, and only that', (t) async {
    final pc = await open(t);
    fake.hear(items(0, [for (var n = 0; n < 30; n++) text(n, 'line $n\n\nmore', n.isEven ? 'user' : 'text')]));
    await settle(t);
    ScrollPosition page() =>
        t.state<ScrollableState>(find.descendant(of: find.byType(Conversation), matching: find.byType(Scrollable)).first).position;
    fake.hear({'t': 'tab', 'key': 1, 'set': {'busy': false, 'worked': 7}});
    await settle(t);
    expect(page().pixels, page().maxScrollExtent, reason: 'also what is no message moves it');
    await t.drag(find.byType(Conversation), const Offset(0, 300));
    await settle(t);
    final here = page().pixels;
    expect(here, lessThan(page().maxScrollExtent - 200));
    fake.hear(items(30, [text(30, 'new\n\nlines')]));
    await settle(t);
    expect(page().pixels, here, reason: 'who reads above is left alone');
    await end(t, pc);
  });

  testWidgets('back closes the side panel, not the app', (t) async {
    final pc = await open(t);
    bool android() => t.widget<PopScope>(find.descendant(of: find.byType(Home), matching: find.byWidgetPredicate((w) => w is PopScope)).first).canPop;
    expect(android(), true);
    await t.tap(find.byTooltip('Side panel'));
    await settle(t);
    expect(find.text('New chat'), findsOneWidget);
    expect(android(), false);
    await t.binding.handlePopRoute();
    await settle(t);
    expect(find.text('New chat'), findsNothing);
    expect(android(), true);
    await end(t, pc);
  });

  testWidgets('what is asked for while the line comes back is sent then, once, and only to the same tab', (t) async {
    final pc = await connected();
    await t.pump();
    Object? got, error;
    void upload() => pc.ask('upload', {'name': 'a'}).then((v) => got = v, onError: (Object e) => error = e);
    fake.gone();
    fake.said.clear();
    upload();
    await t.pump(const Duration(seconds: 1));
    expect((got, error, fake.said.length), (null, null, 0));
    fake.answers = (v) => v['do'];
    fake.there();
    await t.pump(const Duration(seconds: 1));
    expect(got, null, reason: 'the tabs are not known yet');
    fake.hear({'t': 'hub', 'set': hub()});
    await t.pump(const Duration(seconds: 1));
    expect((got, error), ('upload', null));
    expect(fake.said.where((v) => v['do'] == 'upload').length, 1);

    fake.gone();
    upload();
    fake.there();
    fake.hear({'t': 'hub', 'set': hub([{'key': 1, 'name': 'Another', 'sign': 'quiet'}])});
    await t.pump(const Duration(seconds: 1));
    expect('$error', contains('another'));
    expect(fake.said.where((v) => v['do'] == 'upload').length, 1);
    pc.hangUp();
    await t.pump(const Duration(seconds: 100));
  });
}
