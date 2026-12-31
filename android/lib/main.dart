/// Claude HUD on the phone: the conversations of the PC. See `docs/PHONE.md`.
library;

import 'dart:async';

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import 'background.dart';
import 'home.dart';
import 'look.dart';
import 'pages.dart';
import 'pc.dart';
import 'store.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  final pc = Pc(SecureStore());
  await pc.load();
  runApp(App(pc));
}

class App extends StatefulWidget {
  const App(this.pc, {super.key, this.ask = unlock});
  final Pc pc;

  /// Asks for fingerprint or PIN.
  final Future<bool> Function() ask;

  @override
  State<App> createState() => _AppState();
}

class _AppState extends State<App> with WidgetsBindingObserver {
  /// So long it may be away, for a picture or another app, before it is locked, and its line rests or ends.
  static const _away = Duration(minutes: 1);

  late bool _locked = widget.pc.lock.value && widget.pc.paired.value;
  bool _asks = false;
  DateTime? _left;
  Timer? _ends;
  final _pages = GlobalKey<NavigatorState>();
  late final _behind = Background(pc, (tab) {
    _pages.currentState?.popUntil((page) => page.isFirst);
    pc.open(tab);
  });

  Pc get pc => widget.pc;

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
    _behind;
    pc.updates.watch();
    if (_locked) {
      WidgetsBinding.instance.addPostFrameCallback((_) => _unlock());
    } else {
      pc.call();
    }
  }

  @override
  void dispose() {
    _ends?.cancel();
    pc.updates.rest();
    _behind.dispose();
    WidgetsBinding.instance.removeObserver(this);
    super.dispose();
  }

  Future<void> _unlock() async {
    if (_asks) return;
    _asks = true;
    final yes = await widget.ask();
    _asks = false;
    if (!yes || !mounted) return;
    setState(() => _locked = false);
    if (pc.reach.value != Reach.there) pc.call();
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    if (_asks) return;
    switch (state) {
      case AppLifecycleState.inactive:
        // Left open while the app is switched, the screen can stay pushed up without a keyboard on the way back.
        FocusManager.instance.primaryFocus?.unfocus();
        _behind.leave();
      case AppLifecycleState.paused:
        _left = DateTime.now();
        pc.updates.rest();
        _ends?.cancel();
        _ends = Timer(_away, () => _behind.stays ? pc.rest() : pc.hangUp());
      case AppLifecycleState.resumed:
        _ends?.cancel();
        _behind.back();
        pc.wake();
        pc.updates.watch();
        final left = _left;
        _left = null;
        if (left == null) return;
        if (DateTime.now().difference(left) >= _away && pc.lock.value && pc.paired.value) {
          setState(() => _locked = true);
          _unlock();
        } else if (pc.reach.value != Reach.there) {
          pc.call();
        }
      default:
    }
  }

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: Listenable.merge([pc.look, pc.paired]),
    builder: (context, _) {
      final skin = Skin(pc.look.value);
      return Dress(
        skin: skin,
        child: AnnotatedRegion<SystemUiOverlayStyle>(
          value: SystemUiOverlayStyle.light.copyWith(
            statusBarColor: skin['strip'],
            systemNavigationBarColor: skin.back,
          ),
          child: MaterialApp(
            title: 'Claude HUD',
            debugShowCheckedModeBanner: false,
            theme: skin.theme,
            // At once, as on the PC: our own colours do not fade either, and two looks mixed are none.
            themeAnimationStyle: AnimationStyle.noAnimation,
            // Over all pages, also those that are open above the first one.
            builder: (context, page) => Stack(children: [
              // What is behind the lock stays as it was, but can't be seen, touched or read out.
              Offstage(offstage: _locked, child: page!),
              if (_locked) Locked(_unlock),
            ]),
            navigatorKey: _pages,
            home: pc.paired.value ? Home(pc) : Pairing(pc),
          ),
        ),
      );
    },
  );
}
