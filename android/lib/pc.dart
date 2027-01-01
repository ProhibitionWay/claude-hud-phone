/// What this phone knows of Claude HUD on the PC, and how it asks for something there. The messages: `docs/PHONE.md`.
library;

import 'dart:async';
import 'dart:convert';

import 'package:flutter/foundation.dart';

import 'line.dart';
import 'look.dart';
import 'store.dart';
import 'update.dart';

typedef Json = Map<String, dynamic>;

enum Reach { calling, there, gone }

/// Why the PC did not do it, in words for the owner.
class Refused implements Exception {
  const Refused(this.why);
  final String why;

  @override
  String toString() => why;
}

/// A part of the state, of which only changes come.
class Part extends ChangeNotifier {
  Json all = {};

  dynamic operator [](String key) => all[key];

  List<Json> list(String key) => (all[key] as List? ?? const []).cast<Json>();

  void put(Json set) {
    all.addAll(set);
    notifyListeners();
  }

  void clear() {
    all = {};
    notifyListeners();
  }
}

/// The conversation on screen.
class Talk extends ChangeNotifier {
  List<Json> items = [];
  int first = 0;
  String text = '', thinking = '';

  /// Goes up with each other conversation: then the page starts at its end.
  int turn = 0;
  bool _earlier = false;

  void clear() {
    items = [];
    first = 0;
    text = thinking = '';
    turn++;
    _earlier = false;
    notifyListeners();
  }

  /// Older ones were asked for.
  void wantsEarlier() => _earlier = true;

  void take(Json v) {
    final int first = v['first'], from = v['from'];
    final list = (v['list'] as List).cast<Json>();
    final whole = from == first;
    if (whole && !_earlier && items.isNotEmpty) turn++;
    if (whole) _earlier = false;
    items = [...items.take(whole ? 0 : from - first), ...list];
    this.first = first;
    notifyListeners();
  }

  void live(Json v) {
    final add = v['add'] == true;
    text = (add ? text : '') + (v['text'] as String? ?? '');
    thinking = (add ? thinking : '') + (v['thinking'] as String? ?? '');
    notifyListeners();
  }
}

/// A PC this phone was added to: its name, as it tells it, and the keys.
class Known {
  Known(this.peer, [this.name = 'PC']);
  final Json peer;
  String name;

  Json get kept => {'name': name, 'peer': peer};
}

class Pc {
  Pc(this.store, {Talks? Function(Json what, void Function(Json) hear)? line}) : _line = line ?? Line.start;

  final Store store;
  final Talks? Function(Json what, void Function(Json) hear) _line;

  final reach = ValueNotifier(Reach.calling);

  /// The way that worked, and after a failure what each of them said.
  String way = '';
  List<String> tried = const [];

  /// Whether this phone has been added to a PC.
  final paired = ValueNotifier(false);
  final hub = Part(), tab = Part();
  final talk = Talk();

  /// Why the tab on screen can't be shown yet.
  final problem = ValueNotifier<String?>(null);

  /// The tab on screen. Null: the page for a new one.
  final key = ValueNotifier<int?>(null);
  final look = ValueNotifier(Look.jarvis);
  final lock = ValueNotifier(true);

  /// Whether the line stays while another app is on screen. Null: the owner was not asked yet.
  final stay = ValueNotifier<bool?>(null);

  /// Newer versions of this app.
  late final updates = Updates(store, check: _checked);

  /// Asks Android for what that needs, and switches it on. False: Android does not allow it.
  Future<bool> Function()? askToStay;

  /// The app is away for longer: the PC tells only of its tabs, not all that happens in the one on screen.
  bool _rests = false;

  /// A tab that is to be shown as soon as it can.
  int? _wish;

  /// Messages that were not sent yet, by tab. Null: the page for a new one.
  final drafts = <int?, Draft>{};

  /// When Claude has begun what it does now.
  DateTime? since;

  /// The look the owner has chosen here. Null: that of the PC.
  Look? ownLook;

  /// The chats in the side panel are folded away.
  final chatsShut = ValueNotifier(false);
  /// The number of the newest note of "What's new" that was dismissed on this phone.
  final newsSeen = ValueNotifier(0);

  /// All the PCs this phone was added to, in the order they were added, and the one that is used now.
  final pcs = ValueNotifier<List<Known>>(const []);
  Known? now;
  int _lines = 0;
  Talks? _call;
  final _asked = <int, Completer<dynamic>>{};

  /// Since when it has been calling, or the line has been gone.
  DateTime _since = DateTime(0);
  static const _patience = Duration(seconds: 12);
  int _n = 0;
  bool _seen = false;
  String? _last;
  bool _chosen = false;
  int _sees = 0;

  /// The number of the last wish to see a tab.
  int _seeing = 0;

  Draft get draft => drafts.putIfAbsent(key.value, Draft.new);
  String get name => now?.name ?? 'PC';

  Future<void> load() async {
    ownLook = Look.read(await store.read('look'));
    look.value = ownLook ?? Look.read(await store.read('pc_look')) ?? Look.jarvis;
    flatJarvis.value = await store.read('jarvis') == 'flat';
    flatClawd.value = await store.read('clawd') == 'flat';
    flatCyber.value = await store.read('cyber') == 'flat';
    chatsShut.value = await store.read('chats') == 'shut';
    newsSeen.value = int.tryParse(await store.read('news') ?? '') ?? 0;
    lock.value = await store.read('lock') != 'off';
    stay.value = switch (await store.read('stay')) { 'on' => true, 'off' => false, _ => null };
    _last = await store.read('tab');
    final kept = await store.read('pcs'), one = await store.read('peer');
    if (kept != null) {
      final all = jsonDecode(kept) as Json;
      pcs.value = [for (final p in (all['all'] as List).cast<Json>()) Known(p['peer'] as Json, p['name'] as String)];
      now = pcs.value.elementAtOrNull(all['now'] as int? ?? 0) ?? pcs.value.firstOrNull;
    } else if (one != null) {
      // Up to v0.1.1 there was one.
      now = Known(jsonDecode(one) as Json);
      pcs.value = [now!];
      await _keep();
      await store.write('peer', null);
    }
    paired.value = now != null;
  }

  Future<void> _keep() => store.write('pcs', pcs.value.isEmpty
      ? null : jsonEncode({'now': pcs.value.indexOf(now ?? pcs.value.first), 'all': [for (final p in pcs.value) p.kept]}));

  void wear(Look? own) {
    ownLook = own;
    store.write('look', own?.name);
    look.value = own ?? Look.read(hub['look']) ?? look.value;
  }

  void flatWith(bool on) {
    flatJarvis.value = on;
    store.write('jarvis', on ? 'flat' : null);
  }

  void flatClawdWith(bool on) {
    flatClawd.value = on;
    store.write('clawd', on ? 'flat' : null);
  }

  void flatCyberWith(bool on) {
    flatCyber.value = on;
    store.write('cyber', on ? 'flat' : null);
  }

  void dismissNews(int newest) {
    newsSeen.value = newest;
    store.write('news', '$newest');
  }

  void shutChats(bool on) {
    chatsShut.value = on;
    store.write('chats', on ? 'shut' : null);
  }

  void lockWith(bool on) {
    lock.value = on;
    store.write('lock', on ? null : 'off');
  }

  void stayWith(bool on) {
    stay.value = on;
    store.write('stay', on ? 'on' : 'off');
  }

  // The line.

  void call() {
    hangUp();
    final peer = now?.peer;
    if (peer == null) return;
    reach.value = Reach.calling;
    _since = DateTime.now();
    // What an ended line still had to say is of another PC.
    final n = ++_lines;
    _call = _line({'peer': peer}, (v) => n == _lines ? _news(v) : null);
  }

  void hangUp() {
    _lines++;
    _call?.end();
    _call = null;
    _gone();
  }

  /// Paired: from now on with this PC. The others stay.
  Future<void> meet(Json peer) async {
    final known = Known(peer);
    pcs.value = [...pcs.value, known];
    await turnTo(known);
    paired.value = true;
  }

  /// Another of the PCs. What was on screen belongs to the one before.
  Future<void> turnTo(Known? to) async {
    if (to == now) return;
    hangUp();
    now = to;
    _last = null;
    drafts.clear();
    hub.clear();
    tab.clear();
    talk.clear();
    key.value = null;
    problem.value = null;
    since = null;
    _chosen = false;
    pcs.value = [...pcs.value];
    call();
    await _keep();
    for (final k in ['tab', 'pc_look']) {
      await store.write(k, null);
    }
  }

  /// Forgets this PC and all that came from it, and goes on with the next one.
  Future<void> forget(Known gone) async {
    pcs.value = [for (final p in pcs.value) if (p != gone) p];
    if (gone == now) await turnTo(pcs.value.firstOrNull);
    await _keep();
    paired.value = now != null;
  }

  void _gone() {
    if (reach.value == Reach.there) {
      reach.value = Reach.gone;
      _since = DateTime.now();
    }
    _seen = false;
    final open = _asked.values.toList();
    _asked.clear();
    for (final c in open) {
      c.completeError(const Refused("The PC can't be reached. Whether it has got this is not known"));
    }
  }

  void _news(Json v) {
    switch (v['t']) {
      case 'there':
        way = v['way'] as String? ?? '';
        reach.value = Reach.there;
        // The tabs may be others now, if the app on the PC was started again.
        _chosen = false;
      case 'gone':
        _gone();
        // It calls again by itself, on every way. Only if all of them fail the owner hears of it.
        reach.value = Reach.calling;
      case 'failed':
        tried = (v['tried'] as List? ?? const []).cast<String>();
        reach.value = Reach.gone;
      case 'heard':
        _hear(v['what'] as Json);
    }
  }

  void _hear(Json v) {
    switch (v['t']) {
      case 'hello':
        final address = v['address'] as String? ?? '';
        final peer = now?.peer;
        if (address.isNotEmpty && peer != null && peer['address'] != address) {
          peer['address'] = address;
          _keep();
        }
      case 'hub':
        hub.put(v['set'] as Json);
        final called = hub['pc'] as String? ?? '';
        if (called.isNotEmpty && now != null && now!.name != called) {
          now!.name = called;
          pcs.value = [...pcs.value];
          _keep();
        }
        final theirs = Look.read(hub['look']);
        if (theirs != null) {
          store.write('pc_look', theirs.name);
          look.value = ownLook ?? theirs;
        }
        _choose();
      case 'tab' when _seen && v['key'] == key.value:
        final set = v['set'] as Json;
        if (set.containsKey('since')) {
          final s = set['since'] as int?;
          since = s == null ? null : DateTime.fromMillisecondsSinceEpoch(s * 1000);
        }
        tab.put(set);
      case 'items' when _seen:
        talk.take(v);
      case 'live' when _seen:
        talk.live(v);
      case 'back':
        draft.pictures.addAll([for (final p in v['pictures'] as List? ?? const []) base64Decode(p as String)]);
        draft
          ..add(v['text'] as String? ?? '')
          ..changed();
      case 'closed' when v['key'] == key.value:
        _chosen = false;
        key.value = null;
        _last = null;
        _choose();
      case 'answer':
        final waits = _asked.remove(v['n']);
        final error = v['error'] as String?;
        // What comes before this is still of the tab before; what comes after it may be here already.
        if (v['n'] == _seeing && error == null) _seen = key.value != null;
        error == null ? waits?.complete(v['v']) : waits?.completeError(Refused(error));
    }
  }

  /// After connecting: the tab that was open, else the one that needs somebody, else the first.
  void _choose() {
    if (_chosen || hub.all['tabs'] == null) return;
    if (_rests) return;
    _chosen = true;
    final tabs = hub.list('tabs');
    final wish = tabs.where((t) => t['key'] == _wish && _wish != null).toList();
    _wish = null;
    if (tabs.isEmpty) return see(null);
    final here = tabs.where((t) => t['key'] == key.value && key.value != null);
    final last = tabs.where((t) => t['name'] == _last);
    final asks = tabs.where((t) => t['sign'] == 'asks');
    see([...wish, ...here, ...last, ...asks, ...tabs].first['key'] as int);
  }

  void rest() {
    if (_rests) return;
    _rests = true;
    _seen = false;
    _sees++;
    if (reach.value == Reach.there) _say('see', {'key': null}).ignore();
  }

  void wake() {
    if (!_rests) return;
    _rests = false;
    if (reach.value != Reach.there || _chosen && key.value == null && _wish == null) return;
    _chosen = false;
    _choose();
  }

  /// From a notification: the app may still rest, or be without its line.
  void open(int tab) {
    _wish = tab;
    if (!_rests && _chosen && reach.value == Reach.there) {
      _chosen = false;
      _choose();
    }
  }

  // What the owner does.

  /// Shows this tab, or the page for a new one.
  void see(int? to) {
    final other = to != key.value;
    // It is on screen already: asking again would only make the page jump.
    if (!other && _seen && reach.value == Reach.there) return;
    key.value = to;
    _seen = false;
    problem.value = null;
    if (other) {
      tab.clear();
      talk.clear();
      since = null;
    }
    if (to != null) {
      _last = hub.list('tabs').where((t) => t['key'] == to).map((t) => t['name'] as String).firstOrNull ?? _last;
      store.write('tab', _last);
    }
    _see(++_sees);
  }

  Future<void> _see(int turn) async {
    final to = key.value;
    try {
      final done = _say('see', {'key': to});
      _seeing = _n;
      await done;
      if (turn == _sees) problem.value = null;
    } on Refused catch (e) {
      if (turn != _sees || reach.value != Reach.there) return;
      problem.value = e.why;
      // Claude starts there; or Windows asks for admin rights.
      await Future<void>.delayed(const Duration(milliseconds: 700));
      final there = hub.list('tabs').any((t) => t['key'] == to);
      if (turn == _sees && reach.value == Reach.there && there) _see(turn);
    }
  }

  /// `n` and `do` are its own: nothing in `more` may take their place, else the answer finds nobody.
  Future<dynamic> _say(String what, Json more, [Duration patience = const Duration(seconds: 90)]) {
    final n = ++_n;
    final done = Completer<dynamic>.sync();
    _asked[n] = done;
    if (reach.value != Reach.there || !(_call?.say({...more, 'n': n, 'do': what}) ?? false)) {
      _asked.remove(n);
      return Future.error(const Refused("The PC can't be reached"));
    }
    return done.future.timeout(patience, onTimeout: () {
      _asked.remove(n);
      throw const Refused('The PC gives no answer');
    });
  }

  /// Claude on the PC reads a new version of this app before it is installed.
  Future<Checked> _checked(String from, String to) async {
    if (reach.value != Reach.there) await _back();
    try {
      final v = await _say('check_update', {'from': from, 'to': to}, const Duration(minutes: 16)) as Map;
      return Checked(v['sha256'] as String, v['said'] as String);
    } on Refused catch (e) {
      throw e.why;
    }
  }

  /// Asks for something in the tab on screen. Throws `Refused`.
  Future<dynamic> ask(String what, [Json more = const {}]) async {
    final to = key.value, name = _nameOf(to);
    if (reach.value != Reach.there) {
      await _back();
      // The app on the PC may have been started again meanwhile, with other tabs.
      if (key.value != to || _nameOf(to) != name) throw const Refused('The tab is another one now. Nothing was sent');
    }
    return _say(what, {'key': to, ...more});
  }

  String? _nameOf(int? key) => hub.list('tabs').where((t) => t['key'] == key).firstOrNull?['name'] as String?;

  /// Android cuts the line some seconds after the app goes to the background, for example to pick a file. Then it only has to come back.
  Future<void> _back() async {
    while (_call != null && DateTime.now().difference(_since) < _patience) {
      await Future<void>.delayed(const Duration(milliseconds: 100));
      if (reach.value == Reach.there && _chosen) return;
    }
    throw const Refused("The PC can't be reached");
  }
}

/// A message that is being written.
class Draft extends ChangeNotifier {
  String text = '';
  final pictures = <Uint8List>[];

  bool get empty => text.trim().isEmpty && pictures.isEmpty;

  /// Something from elsewhere is put at the end.
  void add(String more) {
    if (more.isEmpty) return;
    text = text.trim().isEmpty ? more : '${text.trimRight()}${more.contains('\n') ? '\n' : ' '}$more';
    notifyListeners();
  }

  void set(String all) {
    text = all;
    notifyListeners();
  }

  void changed() => notifyListeners();

  void clear() {
    text = '';
    pictures.clear();
    notifyListeners();
  }
}
