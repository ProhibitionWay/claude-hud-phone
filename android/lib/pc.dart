/// What this phone knows of Claude HUD on the PC, and how it asks for something there. The messages: `docs/PHONE.md`.
library;

import 'dart:async';
import 'dart:convert';

import 'package:flutter/foundation.dart';

import 'line.dart';
import 'look.dart';
import 'store.dart';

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

class Pc {
  Pc(this.store, {Talks? Function(Json what, void Function(Json) hear)? line}) : _line = line ?? Line.start;

  final Store store;
  final Talks? Function(Json what, void Function(Json) hear) _line;

  final reach = ValueNotifier(Reach.calling);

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

  /// Messages that were not sent yet, by tab. Null: the page for a new one.
  final drafts = <int?, Draft>{};

  /// When Claude has begun what it does now.
  DateTime? since;

  /// The look the owner has chosen here. Null: that of the PC.
  Look? ownLook;
  Json? _peer;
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
  String get name => hub['pc'] as String? ?? 'PC';

  Future<void> load() async {
    final peer = await store.read('peer');
    ownLook = Look.read(await store.read('look'));
    look.value = ownLook ?? Look.read(await store.read('pc_look')) ?? Look.jarvis;
    lock.value = await store.read('lock') != 'off';
    _last = await store.read('tab');
    if (peer != null) {
      _peer = jsonDecode(peer) as Json;
      paired.value = true;
    }
  }

  void wear(Look? own) {
    ownLook = own;
    store.write('look', own?.name);
    look.value = own ?? Look.read(hub['look']) ?? look.value;
  }

  void lockWith(bool on) {
    lock.value = on;
    store.write('lock', on ? null : 'off');
  }

  // The line.

  void call() {
    hangUp();
    final peer = _peer;
    if (peer == null) return;
    reach.value = Reach.calling;
    _since = DateTime.now();
    _call = _line({'peer': peer}, _news);
  }

  void hangUp() {
    _call?.end();
    _call = null;
    _gone();
  }

  /// Paired: from now on with this PC.
  Future<void> meet(Json peer) async {
    _peer = peer;
    await store.write('peer', jsonEncode(peer));
    paired.value = true;
    call();
  }

  /// Forgets the PC and all that came from it.
  Future<void> forget() async {
    hangUp();
    _peer = null;
    for (final k in ['peer', 'tab', 'pc_look']) {
      await store.write(k, null);
    }
    _last = null;
    drafts.clear();
    hub.clear();
    tab.clear();
    talk.clear();
    key.value = null;
    paired.value = false;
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
        reach.value = Reach.there;
        // The tabs may be others now, if the app on the PC was started again.
        _chosen = false;
      case 'gone':
        _gone();
      case 'failed':
        reach.value = Reach.gone;
      case 'heard':
        _hear(v['what'] as Json);
    }
  }

  void _hear(Json v) {
    switch (v['t']) {
      case 'hello':
        final address = v['address'] as String? ?? '';
        if (address.isNotEmpty && _peer != null && _peer!['address'] != address) {
          _peer!['address'] = address;
          store.write('peer', jsonEncode(_peer));
        }
      case 'hub':
        hub.put(v['set'] as Json);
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
        draft.add(v['text'] as String? ?? '');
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
    _chosen = true;
    final tabs = hub.list('tabs');
    if (tabs.isEmpty) return see(null);
    final here = tabs.where((t) => t['key'] == key.value && key.value != null);
    final last = tabs.where((t) => t['name'] == _last);
    final asks = tabs.where((t) => t['sign'] == 'asks');
    see([...here, ...last, ...asks, ...tabs].first['key'] as int);
  }

  // What the owner does.

  /// Shows this tab, or the page for a new one.
  void see(int? to) {
    final other = to != key.value;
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

  Future<dynamic> _say(String what, Json more) {
    final n = ++_n;
    final done = Completer<dynamic>.sync();
    _asked[n] = done;
    if (reach.value != Reach.there || !(_call?.say({'n': n, 'do': what, ...more}) ?? false)) {
      _asked.remove(n);
      return Future.error(const Refused("The PC can't be reached"));
    }
    return done.future.timeout(const Duration(seconds: 90), onTimeout: () {
      _asked.remove(n);
      throw const Refused('The PC gives no answer');
    });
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
