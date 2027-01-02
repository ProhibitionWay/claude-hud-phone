/// While another app is on screen: the line stays, and a notification says when Claude needs somebody. The other side is
/// `MainActivity.kt` and `StayService.kt`.
library;

import 'dart:async';

import 'package:flutter/services.dart';

import 'pc.dart';

class Background {
  Background(this.pc, this.open) {
    pc.hub.addListener(_look);
    pc.reach.addListener(_reached);
    pc.askToStay = turnOn;
    _android.setMethodCallHandler((call) async {
      if (call.method == 'open') open(call.arguments as int);
    });
    // Started by a notification.
    _ask<int>('opened').then((tab) => tab == null ? null : open(tab));
  }

  static const _android = MethodChannel('claude_hud/background');

  /// Saved questions are told only once Claude has stopped, not between two of its turns.
  static const stopped = Duration(seconds: 5);

  /// So long until it calls again after no way has worked: a phone that calls all night is empty in the morning.
  static const _pause = Duration(minutes: 2);

  final Pc pc;

  /// The tab of a notification that was tapped.
  final void Function(int tab) open;

  bool _away = false, _asks = false;
  Timer? _later, _again;

  /// What the owner knows of already: the tabs that ask, and how many saved questions each has.
  final _asking = <int>{};
  final _saved = <int, int>{};

  Future<T?> _ask<T>(String what, [Json? more]) async {
    try {
      return await _android.invokeMethod<T>(what, more);
    } on PlatformException {
      return null;
    } on MissingPluginException {
      return null;
    }
  }

  /// Switches it on, if Android lets this app notify somebody.
  Future<bool> turnOn() async {
    if (_asks) return false;
    _asks = true;
    final yes = await _ask<bool>('ask') ?? false;
    _asks = false;
    pc.stayWith(yes);
    return yes;
  }

  bool get _on => pc.stay.value == true && pc.paired.value;

  /// Another app comes to the front. From there it could not be started any more.
  void leave() {
    if (_away || _asks || !_on) return;
    _away = true;
    _asking.clear();
    _saved.clear();
    for (final t in pc.hub.list('tabs')) {
      if (t['sign'] == 'asks') _asking.add(t['key'] as int);
      _saved[t['key'] as int] = _count(t);
    }
    _ask<bool>('start', {'text': _state}).then((yes) {
      if (yes != true) _away = false;
    });
  }

  /// Whether the line stays while the app is away.
  bool get stays => _away;

  void back() {
    _later?.cancel();
    _again?.cancel();
    if (!_away) return;
    _away = false;
    _ask<void>('stop');
    // The tabs show it themselves.
    _ask<void>('clear');
  }

  void dispose() {
    back();
    pc.hub.removeListener(_look);
    pc.reach.removeListener(_reached);
  }

  String get _state => switch (pc.reach.value) {
    Reach.there => 'Connected to ${pc.name}',
    Reach.calling => 'Connecting to ${pc.name}',
    Reach.gone => "${pc.name} can't be reached",
  };

  void _reached() {
    final there = pc.reach.value == Reach.there;
    // The first time, while the owner looks at it: Android asks.
    if (there && !_away && pc.stay.value == null) turnOn();
    if (!_away) return;
    _ask<void>('state', {'text': _state});
    _again?.cancel();
    if (pc.reach.value != Reach.gone) return;
    _again = Timer(_pause, pc.call);
    // Not within its own news.
    scheduleMicrotask(() => _away && pc.reach.value == Reach.gone ? pc.hangUp() : null);
  }

  static int _count(Json tab) => tab['questions'] as int? ?? 0;

  void _look() {
    if (!_away || pc.reach.value != Reach.there) return;
    final tabs = pc.hub.list('tabs');
    for (final t in tabs) {
      final key = t['key'] as int, n = _count(t);
      if (t['sign'] == 'asks') {
        if (_asking.add(key)) _tell(t, 'Claude has a question for you');
      } else if (_asking.remove(key)) {
        _ask<void>('clear', {'key': key});
      }
      if (n < (_saved[key] ?? 0)) {
        _saved[key] = n;
        if (!_asking.contains(key)) _ask<void>('clear', {'key': key});
      }
    }
    for (final key in {..._asking, ..._saved.keys}.difference({for (final t in tabs) t['key']})) {
      _asking.remove(key);
      _saved.remove(key);
      _ask<void>('clear', {'key': key});
    }
    _later?.cancel();
    _later = Timer(stopped, _lookLater);
  }

  void _lookLater() {
    if (!_away || pc.reach.value != Reach.there) return;
    for (final t in pc.hub.list('tabs')) {
      final n = _count(t);
      if (const ['working', 'compacting', 'asks', 'limit', 'queued', 'testing'].contains(t['sign']) || n <= (_saved[t['key']] ?? 0)) continue;
      _saved[t['key'] as int] = n;
      _tell(t, n == 1 ? '1 question waits for you' : '$n questions wait for you');
    }
  }

  void _tell(Json tab, String text) => _ask<void>('tell', {'key': tab['key'], 'title': '${tab['name']}', 'text': text});
}
