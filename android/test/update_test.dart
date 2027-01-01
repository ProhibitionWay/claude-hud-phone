import 'package:flutter/services.dart';
import 'package:claude_hud_phone/home.dart';
import 'package:claude_hud_phone/look.dart';
import 'package:claude_hud_phone/store.dart';
import 'package:claude_hud_phone/update.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

const sum = '0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef';

Map<String, Object?> release(String tag, {String? url, String digest = 'sha256:$sum', int size = 1000}) => {
  'tag_name': tag,
  'assets': [
    {
      'name': 'claude-hud-phone-$tag.apk',
      'browser_download_url':
          url ?? 'https://github.com/ProhibitionWay/claude-hud-phone/releases/download/$tag/claude-hud-phone-$tag.apk',
      'size': size,
      'digest': digest,
    },
  ],
};

class Faked implements Outside {
  Faked(this.answer);
  Object? answer;
  int asked = 0;
  final installed = <(String, String)>[];
  String? inTheWay;
  bool breaks = false;

  @override
  Future<Object?> newest() async {
    asked++;
    if (breaks) throw Exception('no line');
    return answer;
  }

  @override
  Future<String> load(Release what, void Function(int) got) async {
    if (breaks) throw Exception('no line');
    got(what.size);
    return 'update.apk';
  }

  @override
  Future<String?> install(String file, String sha256) async {
    installed.add((file, sha256));
    return inTheWay;
  }
}

void main() {
  test('only an app of the project, with its size and its hash, counts as a release', () {
    final r = Release.read(release('v1.2.3'))!;
    expect((r.version, r.size, r.sha256), ('1.2.3', 1000, sum));
    for (final bad in [
      null,
      'text',
      release('1.2.3'),
      release('v1.2'),
      release('v1.2.3', url: 'https://example.com/claude-hud-phone-v1.2.3.apk'),
      release('v1.2.3', url: 'https://github.com/ProhibitionWay/claude-hud-phone/releases/download/../../x/y.apk'),
      release('v1.2.3', digest: 'md5:abc'),
      release('v1.2.3', size: 0),
      release('v1.2.3', size: 900000000),
      {'tag_name': 'v1.2.3', 'assets': []},
    ]) {
      expect(Release.read(bad), isNull, reason: '$bad');
    }
    expect(Release.newer('0.10.0', '0.9.9'), isTrue);
    expect(Release.newer('0.7.0', '0.7.0'), isFalse);
    expect(Release.newer('0.6.9', '0.7.0'), isFalse);
    expect(Release.newer('9.0.0', 'test'), isFalse);
  });

  test('it looks from time to time by itself, not while switched off, and never in a build for tries', () async {
    final store = MemoryStore(), out = Faked(release('v0.8.0'));
    final u = Updates(store, outside: out, version: '0.7.0');
    await u.look();
    await u.look();
    expect((out.asked, u.found.value?.version), (1, '0.8.0'));

    u.lookWith(false);
    expect(u.found.value, isNull);
    final again = Updates(store, outside: out, version: '0.7.0');
    await again.look();
    expect((out.asked, again.on.value), (1, false));
    await again.look(asked: true);
    expect((out.asked, again.found.value?.version), (2, '0.8.0'));

    final tries = Updates(MemoryStore(), outside: out, version: 'test');
    await tries.look(asked: true);
    expect(out.asked, 2);
  });

  test('one that was hidden stays away until the next one, or until the owner looks', () async {
    final store = MemoryStore(), out = Faked(release('v0.8.0'));
    Updates fresh() => Updates(store, outside: out, version: '0.7.0');
    final u = fresh();
    await u.look();
    u.hide();
    expect(u.found.value, isNull);
    final again = fresh();
    await again.look();
    expect(again.found.value, isNull);
    out.answer = release('v0.9.0');
    final next = fresh();
    await next.look();
    expect(next.found.value?.page.toString(), 'https://github.com/ProhibitionWay/claude-hud-phone/releases/tag/v0.9.0');
    next.hide();
    await next.look(asked: true);
    expect(next.found.value?.version, '0.9.0');
  });

  test('how often it looks is kept, and the button at the top installs what it finds', () async {
    final store = MemoryStore(), out = Faked(release('v0.7.0'));
    Updates fresh() => Updates(store, outside: out, version: '0.7.0', check: (_, _) async => const Checked(sum, 'ok'));
    final u = fresh();
    expect(await u.lookAndGet(), 'This is the newest');
    u.lookEvery(0);
    final again = fresh();
    await again.look();
    await again.look();
    expect((again.every.value, out.asked), (0, 2));
    out.answer = release('v0.8.0');
    expect(await again.lookAndGet(), isNull);
    expect(out.installed, [('update.apk', sum)]);
  });

  test('what goes wrong is said, and by itself it says nothing', () async {
    final out = Faked(release('v0.7.0'));
    final u = Updates(MemoryStore(), outside: out, version: '0.7.0');
    await u.look(asked: true);
    expect((u.found.value, u.says.value), (null, 'This is the newest'));
    out.breaks = true;
    await u.look(asked: true);
    expect(u.says.value, "GitHub can't be reached");

    final quiet = Updates(MemoryStore(), outside: out, version: '0.7.0');
    await quiet.look();
    expect(quiet.says.value, isNull);
  });

  testWidgets('a tap on Update downloads and hands the file to Android with its hash', (t) async {
    final out = Faked(release('v0.8.0'))..inTheWay = 'Not installed';
    var says = sum;
    final asked = <(String, String)>[];
    final u = Updates(MemoryStore(), outside: out, version: '0.7.0', check: (from, to) async {
      asked.add((from, to));
      return Checked(says, 'A button is new.');
    });
    await t.pumpWidget(Dress(skin: Skin(Look.jarvis), child: MaterialApp(home: Scaffold(body: Newer(u)))));
    expect(find.text('Get it now!'), findsNothing);
    await u.look();
    await t.pump();
    expect(find.text('Version 0.8.0 of this app is out'), findsOneWidget);
    await t.tap(find.text('Get it now!'));
    await t.pumpAndSettle();
    expect(out.installed, [('update.apk', sum)]);
    expect(asked, [('0.7.0', '0.8.0')]);
    expect(find.text('Not installed'), findsOneWidget);

    out.breaks = true;
    await t.tap(find.text('Get it now!'));
    await t.pumpAndSettle();
    expect(find.text('The download did not work. Try again'), findsOneWidget);
    expect(out.installed.length, 1);

    // Claude has read another file, says no, or nobody can ask: nothing is downloaded or installed.
    out.breaks = false;
    says = sum.replaceFirst('0', 'f');
    await t.tap(find.text('Get it now!'));
    await t.pumpAndSettle();
    expect(find.textContaining('saw another file'), findsOneWidget);
    u.check = (_, _) async => throw 'Claude stopped it: it sends your files away.';
    await t.tap(find.text('Get it now!'));
    await t.pumpAndSettle();
    expect(find.text('Not installed. Claude stopped it: it sends your files away.'), findsOneWidget);
    // "Copy" takes all of the message, also what the card cuts off.
    String? copied;
    t.binding.defaultBinaryMessenger.setMockMethodCallHandler(SystemChannels.platform, (call) async {
      if (call.method == 'Clipboard.setData') copied = (call.arguments as Map)['text'] as String;
      return null;
    });
    await t.tap(find.text('Copy'));
    await t.pumpAndSettle();
    expect(copied, 'Not installed. Claude stopped it: it sends your files away.');
    u.check = null;
    await t.tap(find.text('Get it now!'));
    await t.pumpAndSettle();
    expect(find.text('Not installed. No PC can check it'), findsOneWidget);
    expect(out.installed.length, 1);
  });
}
