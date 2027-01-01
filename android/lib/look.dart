/// The three looks of Claude HUD. Colours and figures come from `crates/claude-looks`, as on the PC.
library;

import 'dart:ffi' show Pointer, Void;
import 'dart:typed_data';
import 'dart:ui' as ui;

import 'package:flutter/scheduler.dart';
import 'package:material_ui/material_ui.dart';

import 'line.dart';

enum Look {
  jarvis('JARVIS', 'J.A.R.V.I.S'),
  terminal('Claude terminal', 'CLAWD'),
  night('Night City', 'CYBER');

  const Look(this.title, this.who);
  final String title, who;

  static Look? read(Object? name) => values.where((l) => l.name == name).firstOrNull;
}

class Skin {
  Skin._(this.look) : _c = Native.it.colors(look.name).map((k, v) => MapEntry(k, Color(v)));

  factory Skin(Look look) => _all.putIfAbsent(look, () => Skin._(look));
  static final _all = <Look, Skin>{};

  final Look look;
  final Map<String, Color> _c;

  Color operator [](String name) => _c[name]!;
  Color get accent => _c['accent']!;
  Color get dim => _c['dim']!;
  Color get warn => _c['warn']!;
  Color get bad => _c['bad']!;
  Color get good => _c['good']!;
  Color get card => _c['card']!;
  Color get text => _c['text']!;
  Color get strong => _c['strong']!;
  Color get back => _c['back']!;
  Color get deep => _c['deep']!;
  Color get line => _c['line']!;

  bool get terminal => look == Look.terminal;
  bool get night => look == Look.night;

  /// As the PC names a colour (`phone::tone`).
  Color tone(String? name) => _c[name] ?? text;

  /// Letters: narrow in Night City, all of one width in the terminal.
  String? get font => switch (look) {
    Look.jarvis => null,
    Look.terminal => 'monospace',
    Look.night => 'sans-serif-condensed',
  };
  double get size => terminal ? 13.5 : 15;
  TextStyle get body => TextStyle(fontFamily: font, fontSize: size, height: 1.35, color: text);
  TextStyle get small => body.copyWith(fontSize: terminal ? 12.5 : 12, color: dim);
  TextStyle get head => body.copyWith(fontSize: terminal ? 14.5 : 18, fontWeight: FontWeight.w600, color: accent);
  TextStyle get mono => TextStyle(fontFamily: 'monospace', fontSize: 12.5, height: 1.3, color: text);

  /// In Night City each box has its lower right corner cut off.
  OutlinedBorder box(Color? line, [double wide = 1]) {
    final side = line == null ? BorderSide.none : BorderSide(color: line, width: wide);
    return night
        ? BeveledRectangleBorder(side: side, borderRadius: const BorderRadius.only(bottomRight: Radius.circular(9)))
        : RoundedRectangleBorder(side: side, borderRadius: BorderRadius.circular(terminal ? 0 : 4));
  }

  ShapeDecoration boxed(Color fill, [Color? line]) => ShapeDecoration(color: fill, shape: box(line));

  late final ThemeData theme = ThemeData(
    brightness: Brightness.dark,
    fontFamily: font,
    scaffoldBackgroundColor: back,
    canvasColor: back,
    colorScheme: ColorScheme.dark(
      primary: accent,
      onPrimary: back,
      secondary: accent,
      onSecondary: back,
      surface: card,
      onSurface: text,
      error: bad,
      onError: back,
      outline: line,
    ),
    dividerColor: line,
    drawerTheme: DrawerThemeData(backgroundColor: back, shape: const RoundedRectangleBorder()),
    dialogTheme: DialogThemeData(backgroundColor: card, shape: box(line)),
    bottomSheetTheme: BottomSheetThemeData(backgroundColor: card, shape: box(line)),
    snackBarTheme: SnackBarThemeData(
      backgroundColor: card,
      contentTextStyle: body,
      behavior: SnackBarBehavior.floating,
      shape: box(warn),
    ),
    textSelectionTheme: TextSelectionThemeData(
      cursorColor: this['cursor'],
      selectionColor: (night ? this['marked'] : accent).withValues(alpha: 0.35),
      selectionHandleColor: accent,
    ),
    inputDecorationTheme: InputDecorationTheme(hintStyle: body.copyWith(color: dim), border: InputBorder.none),
  );
}

/// Gives the look to all below it.
class Dress extends InheritedWidget {
  const Dress({super.key, required this.skin, required super.child});
  final Skin skin;

  @override
  bool updateShouldNotify(Dress old) => old.skin != skin;
}

extension Dressed on BuildContext {
  Skin get skin => dependOnInheritedWidgetOfExactType<Dress>()!.skin;
}

/// Jarvis as flat shapes instead of in 3D.
final flatJarvis = ValueNotifier(false);

/// Clawd flat, as in the terminal, instead of in 3D.
final flatClawd = ValueNotifier(false);

/// The woman of "Night City" flat instead of in 3D.
final flatCyber = ValueNotifier(false);

/// Jarvis, Clawd or Cyber, who show what Claude does.
class Figure extends StatefulWidget {
  const Figure({super.key, required this.mood, required this.size});
  final String mood;
  final double size;

  @override
  State<Figure> createState() => _FigureState();
}

class _FigureState extends State<Figure> with SingleTickerProviderStateMixin {
  late final Ticker _ticker = createTicker(_tick);
  final _time = ValueNotifier(0.0);
  final _life = Native.it.life();

  /// Since when it is as now, on the clock of the ticker. He goes smoothly from one state to the next (`TURNS` in
  /// `hologram.rs`).
  var _since = Duration.zero, _now = Duration.zero;
  static const _way = Duration(milliseconds: 1500);

  @override
  void initState() {
    super.initState();
    _run();
  }

  @override
  void didUpdateWidget(Figure old) {
    super.didUpdateWidget(old);
    if (old.mood != widget.mood) _since = _now;
    _run();
  }

  void _run() {
    if (widget.mood == 'Offline' || _ticker.isActive) return;
    _since = _now = Duration.zero;
    _ticker.start();
  }

  void _tick(Duration now) {
    _now = now;
    final changes = now - _since < _way;
    // Off, nothing moves, once he has come to rest.
    if (widget.mood == 'Offline' && !changes) return _ticker.stop();
    // As on the PC: 30 pictures in a second, fewer at rest and of Clawd.
    final rate = changes && context.skin.look == Look.jarvis && !flatJarvis.value ? 60 : (widget.mood == 'Idle' && flatJarvis.value) || context.skin.terminal ? 15 : 30;
    final t = (now.inMilliseconds * rate ~/ 1000) / rate % 7200;
    if (t != _time.value) _time.value = t;
  }

  @override
  void dispose() {
    _ticker.dispose();
    _time.dispose();
    Native.it.endLife(_life);
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => ExcludeSemantics(
    child: RepaintBoundary(
      child: CustomPaint(
        size: Size.square(widget.size),
        painter: _Painter(_life, context.skin, widget.mood, _time, MediaQuery.devicePixelRatioOf(context)),
      ),
    ),
  );
}

class _Painter extends CustomPainter {
  _Painter(this.life, this.skin, this.mood, this.time, this.pixels) : super(repaint: Listenable.merge([time, flatJarvis, flatClawd, flatCyber]));
  final Pointer<Void> life;
  final Skin skin;
  final String mood;
  final ValueNotifier<double> time;
  final double pixels;

  @override
  void paint(Canvas canvas, Size size) {
    final all = Native.it.figure(life, skin.look == Look.jarvis && flatJarvis.value ? 'flat' : skin.terminal && flatClawd.value ? 'blocks' : skin.look == Look.night && flatCyber.value ? 'night-flat' : skin.look.name, mood, time.value, size.width, pixels);
    final bytes = all.buffer, reals = Float32List.view(bytes);
    var at = 1;
    // First what covers, then what only adds light.
    for (final light in [false, true]) {
      final points = all[at], corners = all[at + 1];
      final from = at + 2;
      if (points > 0) {
        final vertices = ui.Vertices.raw(
          VertexMode.triangles,
          Float32List.sublistView(reals, from, from + 2 * points),
          colors: Int32List.view(bytes, 4 * (from + 2 * points), points),
          indices: Uint16List.view(bytes, 4 * (from + 3 * points), corners),
        );
        final paint = Paint()..blendMode = light ? BlendMode.plus : BlendMode.srcOver;
        canvas.drawVertices(vertices, BlendMode.dst, paint);
        vertices.dispose();
      }
      at = from + 3 * points + (corners + 1) ~/ 2;
    }
    // The signs of Clawd.
    for (var n = all[at++]; n > 0; n--) {
      final letters = all[at + 3];
      final text = TextPainter(
        text: TextSpan(
          text: String.fromCharCodes(all, at + 4, at + 4 + letters),
          style: TextStyle(fontFamily: 'monospace', fontSize: 0.15 * size.width, color: Color(all[at + 2])),
        ),
        textDirection: TextDirection.ltr,
      )..layout();
      text.paint(canvas, Offset(reals[at], reals[at + 1]) - text.size.center(Offset.zero));
      text.dispose();
      at += 4 + letters;
    }
  }

  @override
  bool shouldRepaint(_Painter old) => old.mood != mood || old.skin != skin || old.pixels != pixels;
}
