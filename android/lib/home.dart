/// The window: tabs, the conversation, and what stands around it. On a wide screen the side panel stays.
library;

import 'dart:async';
import 'dart:math';

import 'package:flutter/rendering.dart';
import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';
import 'package:url_launcher/url_launcher.dart';

import 'around.dart';
import 'field.dart';
import 'items.dart';
import 'look.dart';
import 'md.dart';
import 'pages.dart';
import 'parts.dart';
import 'pc.dart';
import 'side.dart';
import 'swipe.dart';
import 'update.dart';

class Home extends StatefulWidget {
  const Home(this.pc, {super.key});
  final Pc pc;

  @override
  State<Home> createState() => _HomeState();
}

class _HomeState extends State<Home> {
  final _page = GlobalKey<ScaffoldState>();
  final _talk = GlobalKey<ConversationState>();
  final _bars = ValueNotifier(false);

  /// Holds the focus of the question card, see [Passing].
  final _question = FocusNode(debugLabel: 'question');

  /// A panel is open at the side. Flutter does not tell Android by itself that "back" is for it.
  final _panel = ValueNotifier(false);

  /// The panel a swipe has opened: -1 the lists, from the left; 1 the pictures, from the right.
  final _swiped = ValueNotifier(0);

  /// A zoomed picture is moved by the finger: no swipe closes it.
  final _zoomed = ValueNotifier(false);

  Pc get pc => widget.pc;

  void _swipe(int to) {
    if (to != 0) FocusManager.instance.primaryFocus?.unfocus();
    _swiped.value = to;
  }

  @override
  void dispose() {
    _swiped.dispose();
    _zoomed.dispose();
    _panel.dispose();
    _bars.dispose();
    _question.dispose();
    super.dispose();
  }

  void _shut() {
    _swiped.value = 0;
    _page.currentState
      ?..closeDrawer()
      ..closeEndDrawer();
  }

  @override
  Widget build(BuildContext context) {
    final s = context.skin;
    final size = MediaQuery.sizeOf(context);
    final wide = size.width >= 840;
    // Asked here: the Scaffold takes it away from what is inside it.
    final keyboard = MediaQuery.viewInsetsOf(context).bottom > 0;
    Widget side() => Side(pc, leave: _shut, commands: () {
      _page.currentState?.closeDrawer();
      _page.currentState?.openEndDrawer();
    });
    return ListenableBuilder(
      listenable: Listenable.merge([pc.key, _panel, _swiped]),
      builder: (context, _) => PopScope(
        // Back closes nothing by mistake: from the page for a new tab it goes to a tab.
        canPop: !_panel.value && _swiped.value == 0 && (pc.key.value != null || pc.hub.list('tabs').isEmpty),
        onPopInvokedWithResult: (done, _) {
          if (_panel.value || _swiped.value != 0) return _shut();
          final tabs = pc.hub.list('tabs');
          if (!done && tabs.isNotEmpty) pc.see(tabs.first['key'] as int);
        },
        child: Scaffold(
          key: _page,
          onDrawerChanged: (open) => _panel.value = open,
          onEndDrawerChanged: (open) => _panel.value = open,
          drawer: wide ? null : Drawer(width: min(330, size.width * 0.88), child: side()),
          endDrawer: pc.key.value == null ? null : Drawer(width: min(330, size.width * 0.88), child: Commands(pc, leave: _shut)),
          // A swipe opens the lists and the pictures: the menu and the commands open by their buttons.
          drawerEnableOpenDragGesture: false,
          endDrawerEnableOpenDragGesture: false,
          body: SafeArea(
            child: Stack(children: [Row(children: [
              if (wide) ...[SizedBox(width: 290, child: side()), VerticalDivider(width: 1, color: s.line)],
              Expanded(
                child: Column(children: [
                  Tabs(pc, menu: wide ? null : () => _page.currentState?.openDrawer()),
                  Unreached(pc),
                  Newer(pc.updates),
                  Expanded(
                    child: Center(
                      child: ConstrainedBox(
                        constraints: const BoxConstraints(maxWidth: 900),
                        child: pc.key.value == null
                            ? NewTab(pc, key: const ValueKey('new'))
                            // While a question is written to, the keyboard takes half the screen: the card gets the rest.
                            : LayoutBuilder(
                                builder: (context, room) => ListenableBuilder(
                                  listenable: FocusManager.instance,
                                  builder: (context, _) {
                                    final answering = keyboard && _question.hasFocus;
                                    return Column(children: [
                                      Expanded(
                                        child: Swipe(
                                          right: () => _swipe(-1),
                                          left: () => _swipe(1),
                                          child: Conversation(pc, key: _talk),
                                        ),
                                      ),
                                      // No higher than the room: what is written to takes what the cards leave.
                                      ConstrainedBox(
                                        constraints: BoxConstraints(maxHeight: room.maxHeight),
                                        child: Column(mainAxisSize: MainAxisSize.min, children: [
                                          Passing(pc, question: _question,
                                              most: answering ? room.maxHeight : keyboard ? room.maxHeight * 0.3 : null),
                                          Offstage(offstage: answering, child: Gauges(pc, _bars)),
                                          Flexible(
                                            child: Offstage(offstage: answering, child: Field(pc, sent: () => _talk.currentState?.toEnd())),
                                          ),
                                        ]),
                                      ),
                                    ]);
                                  },
                                ),
                              ),
                      ),
                    ),
                  ),
                ]),
              ),
            ]),
              if (pc.key.value != null) ..._panels(s, size),
            ]),
          ),
        ),
      ),
    );
  }

  /// What a swipe opens, over all else.
  List<Widget> _panels(Skin s, Size size) {
    final at = _swiped.value;
    return [
      if (at == -1)
        Positioned.fill(
          key: const ValueKey('dimmed'),
          child: Swipe(
            left: _shut,
            child: GestureDetector(onTap: _shut, child: const ColoredBox(color: Color(0x99000000))),
          ),
        ),
      // Keys: the dimmed layer comes and goes before them.
      Positioned(
        key: const ValueKey('lists'),
        top: 0,
        bottom: 0,
        left: 0,
        width: min(360, size.width * 0.88),
        child: Slid(
          open: at == -1,
          fromLeft: true,
          child: Swipe(left: _shut, child: Material(color: s.deep, child: Boards(pc, leave: _shut))),
        ),
      ),
      Positioned.fill(
        key: const ValueKey('pictures'),
        child: Slid(
          open: at == 1,
          fromLeft: false,
          // The picture that was open is still there the next time.
          keep: true,
          child: ValueListenableBuilder(
            valueListenable: _zoomed,
            builder: (context, zoomed, _) => Swipe(
              right: zoomed ? null : _shut,
              child: Material(
                color: s.deep,
                child: Assets(pc, shown: at == 1, zoomed: (z) => _zoomed.value = z, leave: _shut),
              ),
            ),
          ),
        ),
      ),
    ];
  }
}

/// Why nothing goes on, while the PC can't be reached.
class Unreached extends StatelessWidget {
  const Unreached(this.pc, {super.key});
  final Pc pc;

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: pc.reach,
    builder: (context, _) {
      final s = context.skin;
      if (pc.reach.value == Reach.there) return const SizedBox();
      final calls = pc.reach.value == Reach.calling;
      return Container(
        color: s.card,
        padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
        child: Row(children: [
          const Busy(),
          const SizedBox(width: 10),
          Expanded(
            child: Text(
              calls ? 'Connecting to the PC…' : [
                "The PC can't be reached. Is it on, and Claude HUD open there?", ...pc.tried,
              ].join('\n'),
              style: s.body.copyWith(color: calls ? s.dim : s.warn, fontSize: 14),
            ),
          ),
          if (!calls) Press('Try again', pc.call, small: true),
        ]),
      );
    },
  );
}

/// A newer version of this app is there.
class Newer extends StatelessWidget {
  const Newer(this.updates, {super.key});
  final Updates updates;

  Future<void> _more(BuildContext context, Release newer) async {
    final what = await choose<String>(context, 'Version ${newer.version}', const [
      ('new', 'What is new (GitHub)', 'Opens its page in the browser'),
      ('hide', 'Hide until the next one', ''),
    ], null);
    if (what == 'new') await launchUrl(newer.page, mode: LaunchMode.externalApplication);
    if (what == 'hide') updates.hide();
  }

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: Listenable.merge([updates.found, updates.says, updates.busy]),
    builder: (context, _) {
      final s = context.skin, newer = updates.found.value;
      if (newer == null) return const SizedBox();
      final said = updates.says.value;
      final text = Text(said ?? 'Version ${newer.version} of this app is out',
          style: s.body.copyWith(fontSize: 14), maxLines: 6, overflow: TextOverflow.ellipsis);
      final buttons = <Widget>[
        if (updates.busy.value)
          const Busy()
        else ...[
          Press('Get it now!', updates.install, small: true, about: 'Claude on the PC reads what changed, then Android asks you'),
          const SizedBox(width: 6),
          Press('', () => _more(context, newer), icon: Icons.more_vert, small: true, about: 'What is new, or hide it'),
        ],
      ];
      return Container(
        color: s.card,
        padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
        // What was said can be long: it takes the whole width, and the buttons stand below.
        child: said == null
            ? Row(children: [Expanded(child: text), const SizedBox(width: 8), ...buttons])
            : Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
                text,
                const SizedBox(height: 6),
                Row(mainAxisAlignment: MainAxisAlignment.end, children: [
                  Press('Copy', () {
                    Clipboard.setData(ClipboardData(text: said));
                    tell(context, 'Copied');
                  }, icon: Icons.copy, small: true, about: 'Copies the whole message'),
                  const SizedBox(width: 6),
                  ...buttons,
                ]),
              ]),
      );
    },
  );
}

/// The projects as tabs, each with its sign.
class Tabs extends StatelessWidget {
  const Tabs(this.pc, {super.key, this.menu});
  final Pc pc;
  final VoidCallback? menu;

  static const _told = {
    'asks': 'Needs you',
    'working': 'Working',
    'compacting': 'Compacting the conversation',
    'shell': 'Done, but a command still runs',
    'limit': 'Goes on once the usage limit has reset',
    'queued': 'Waiting in the queue',
    'testing': 'Testing',
    'done': 'Done',
    'quiet': 'Open',
  };

  /// `c`: one of the project's chats, where each has a tab.
  Future<void> _close(BuildContext context, Json t, Json? c) async {
    final what = await choose<String>(context, c == null ? '${t['name']}' : '${t['name']} · ${c['title']}', [
      ('new', 'New chat in a new tab', 'This one goes on beside it'),
      if (c != null) ('end', 'Close this chat', 'The conversation stays in the list'),
      ('close', c == null ? 'Close' : 'Close the project', c == null ? 'The conversation stays in the list' : 'All its chats'),
    ], null);
    if (what == null || !context.mounted) return;
    await attempt(context, () async {
      if (what == 'new') {
        pc.see(t['key'] as int);
        await pc.ask('new_tab');
        return;
      }
      if (what == 'end') {
        pc.see(t['key'] as int);
        final v = await pc.ask('end_chat', {'at': c!['at']});
        if (v is! Map || v['sure'] != true || !context.mounted) return;
        final yes = await sure(context, 'Close this chat?', const [('Claude is at work there. Closing ends it.', null)], 'Close',
            color: context.skin.bad);
        if (yes) await pc.ask('end_chat', {'at': c['at'], 'sure': true});
        return;
      }
      final v = await pc.ask('close', {'key': t['key']});
      if (v is! Map || v['sure'] != true || !context.mounted) return;
      final yes = await sure(context, 'Close ${t['name']}?', const [
        ('Claude is at work there, or messages wait for their time. Closing ends it.', null),
      ], 'Close', color: context.skin.bad);
      if (yes) await pc.ask('close', {'key': t['key'], 'sure': true});
    });
  }

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: Listenable.merge([pc.hub, pc.key]),
    builder: (context, _) {
      final s = context.skin, tabs = pc.hub.list('tabs');
      final asks = tabs.any((t) => t['sign'] == 'asks' && t['key'] != pc.key.value);
      // A project with several chats has a tab for each of them.
      final all = <(Json, Json?)>[
        for (final t in tabs)
          if (t['chats'] is List) for (final c in (t['chats'] as List).cast<Json>()) (t, c) else (t, null),
      ];
      return Container(
        height: 46,
        color: s['strip'],
        child: Row(children: [
          if (menu != null)
            Stack(children: [
              IconButton(tooltip: 'Side panel', icon: Icon(Icons.menu, color: s.accent), onPressed: menu),
              // A tab that needs somebody may be out of sight.
              if (asks) Positioned(right: 8, top: 8, child: CircleAvatar(radius: 4, backgroundColor: s.warn)),
            ]),
          Expanded(
            child: ListView(scrollDirection: Axis.horizontal, padding: const EdgeInsets.only(top: 5), children: [
              for (final (t, c) in all) _tab(context, s, t, c),
              Padding(
                padding: const EdgeInsets.fromLTRB(4, 0, 8, 5),
                child: Press('+', () => pc.see(null), small: true, on: pc.key.value == null, about: 'New tab'),
              ),
            ]),
          ),
        ]),
      );
    },
  );

  Widget _tab(BuildContext context, Skin s, Json t, Json? c) {
    final on = t['key'] == pc.key.value && (c == null || c['on'] == true), sign = '${(c ?? t)['sign']}';
    final name = c == null ? '${t['name']}' : '${t['name']} · ${c['title']}';
    final color = switch (sign) {
      'asks' || 'limit' || 'queued' || 'testing' => s.warn,
      'working' || 'compacting' || 'shell' => s.accent,
      'done' => s.good,
      _ => t['admin'] == true ? s['admin'] : s.dim,
    };
    final questions = (c ?? t)['questions'] as int? ?? 0;
    return Semantics(
      button: true,
      selected: on,
      label: '$name, ${_told[sign] ?? ''}${questions == 0 ? '' : questions == 1 ? ', 1 question for later' : ', $questions questions for later'}',
      excludeSemantics: true,
      child: GestureDetector(
        onTap: () {
          pc.see(t['key'] as int);
          // The PC shows one chat of a project: it changes over to this one.
          if (c != null && c['on'] != true) attempt(context, () => pc.ask('unpark', {'at': c['at']}));
        },
        onLongPress: () => _close(context, t, c),
        child: Container(
          constraints: const BoxConstraints(maxWidth: 190, minWidth: 90),
          margin: const EdgeInsets.only(left: 4),
          padding: const EdgeInsets.symmetric(horizontal: 11),
          decoration: BoxDecoration(
            color: on ? (s.terminal ? s.deep : s['button']) : Colors.transparent,
            borderRadius: s.night ? null : const BorderRadius.vertical(top: Radius.circular(6)),
            border: on && !s.terminal && !s.night ? Border(top: BorderSide(color: s.accent, width: 2)) : null,
          ),
          // Always there, so that the sign turns on when the look changes.
          foregroundDecoration: BoxDecoration(border: on && s.night ? Border(top: BorderSide(color: s.accent, width: 2)) : null),
          child: Row(mainAxisSize: MainAxisSize.min, children: [
            Sign(sign, color),
            const SizedBox(width: 8),
            Flexible(
              child: Text(name, maxLines: 1, overflow: TextOverflow.ellipsis,
                  style: s.body.copyWith(color: t['admin'] == true ? s['admin'] : (on ? s.text : s.dim))),
            ),
            if (questions > 0) Padding(padding: const EdgeInsets.only(left: 7), child: Saved(questions, s.warn)),
          ]),
        ),
      ),
    );
  }
}

/// So many questions are kept for later: a hand with the number in its palm, as on the PC (`draw_questions`).
class Saved extends StatelessWidget {
  const Saved(this.count, this.color, {super.key});
  final int count;
  final Color color;

  @override
  Widget build(BuildContext context) => CustomPaint(size: const Size(18, 22), painter: _HandPainter(count, color));
}

class _HandPainter extends CustomPainter {
  _HandPainter(this.count, this.color);
  final int count;
  final Color color;

  @override
  void paint(Canvas canvas, Size size) {
    const by = 1.55;
    // From the thumb to the little finger, and from the tip to the end of the palm.
    final at = size.center(const Offset(1.4, 0));
    final paint = Paint()
      ..color = color
      ..strokeCap = StrokeCap.round;
    void bar(Offset from, Offset to, double wide) => canvas.drawLine(at + from * by, at + to * by, paint..strokeWidth = wide * by);
    for (final (x, top) in const [(-2.9, -4.6), (-0.6, -6.2), (1.7, -5.6), (4.0, -3.6)]) {
      bar(Offset(x, top), Offset(x, 2), 1.7);
    }
    bar(const Offset(-6, 0.6), const Offset(-2.6, 4.2), 1.9);
    canvas.drawRRect(
      RRect.fromRectAndCorners(Rect.fromPoints(at + const Offset(-3.7, 0.6) * by, at + const Offset(4.8, 7) * by),
          bottomLeft: const Radius.circular(3), bottomRight: const Radius.circular(3)),
      paint,
    );
    final text = TextPainter(
      text: TextSpan(
        text: count > 9 ? '9+' : '$count',
        style: TextStyle(color: Colors.black, fontSize: count > 9 ? 8.5 : 11, height: 1, fontWeight: FontWeight.w600),
      ),
      textDirection: TextDirection.ltr,
    )..layout();
    text.paint(canvas, at + const Offset(0.55, 2.9) * by - text.size.center(Offset.zero));
    text.dispose();
  }

  @override
  bool shouldRepaint(_HandPainter old) => old.count != count || old.color != color;
}

/// The picture on a tab: each state has a shape of its own, not only a colour.
class Sign extends StatefulWidget {
  const Sign(this.sign, this.color, {super.key});
  final String sign;
  final Color color;

  @override
  State<Sign> createState() => _SignState();
}

class _SignState extends State<Sign> with SingleTickerProviderStateMixin {
  late final _turn = AnimationController(vsync: this, duration: const Duration(milliseconds: 1200));

  void _run() {
    final moves = const ['working', 'compacting', 'shell', 'testing'].contains(widget.sign);
    if (moves && !_turn.isAnimating) _turn.repeat();
    if (!moves) _turn.stop();
  }

  @override
  void initState() {
    super.initState();
    _run();
  }

  @override
  void didUpdateWidget(Sign old) {
    super.didUpdateWidget(old);
    _run();
  }

  @override
  void dispose() {
    _turn.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => widget.sign == 'asks'
      ? Icon(Icons.back_hand, size: 14, color: widget.color)
      : RepaintBoundary(child: CustomPaint(size: const Size.square(14), painter: _SignPainter(widget.sign, widget.color, _turn)));
}

class _SignPainter extends CustomPainter {
  _SignPainter(this.sign, this.color, this.turn) : super(repaint: turn);
  final String sign;
  final Color color;
  final Animation<double> turn;

  @override
  void paint(Canvas canvas, Size size) {
    final at = size.center(Offset.zero);
    final line = Paint()
      ..color = color
      ..style = PaintingStyle.stroke;
    switch (sign) {
      case 'working':
        canvas.drawArc(Rect.fromCircle(center: at, radius: 5), turn.value * 2 * pi, 1.5 * pi, false, line..strokeWidth = 2);
      // Two arrowheads that press toward a line in the middle.
      case 'compacting':
        final open = 1 - turn.value * 1.5 % 1;
        line.strokeWidth = 1.5;
        canvas.drawLine(at - const Offset(5, 0), at + const Offset(5, 0), line);
        for (final way in const [-1.0, 1.0]) {
          final tip = at.dy + way * (2 + 1.5 * open), back = tip + way * 2.5;
          canvas.drawPath(
            Path()
              ..moveTo(at.dx - 3, back)
              ..lineTo(at.dx, tip)
              ..lineTo(at.dx + 3, back),
            line,
          );
        }
      case 'shell':
        line.strokeWidth = 1.7;
        canvas.drawPath(
          Path()
            ..moveTo(at.dx - 5.5, at.dy - 4)
            ..lineTo(at.dx - 1.5, at.dy)
            ..lineTo(at.dx - 5.5, at.dy + 4),
          line,
        );
        if (turn.value < 0.5) canvas.drawLine(at + const Offset(0.5, 4.5), at + const Offset(6, 4.5), line);
      // A small hammer that pounds: up slowly, down fast, twice a turn.
      case 'testing':
        final beat = turn.value * 2 % 1;
        final up = beat < 0.75 ? beat / 0.75 : (1 - beat) / 0.25;
        final angle = (200 + 60 * up) * pi / 180;
        final grip = at + const Offset(5, 4.5), along = Offset(cos(angle), sin(angle));
        final head = grip + along * 8, across = Offset(-along.dy, along.dx);
        canvas.drawLine(grip, head, line..strokeWidth = 1.6);
        canvas.drawLine(head - across * 3.2, head + across * 3.2, line..strokeWidth = 3.6);
      // A small clock.
      case 'queued':
        line.strokeWidth = 1.3;
        canvas.drawCircle(at, 5, line);
        canvas.drawPath(
          Path()
            ..moveTo(at.dx, at.dy - 3)
            ..lineTo(at.dx, at.dy)
            ..lineTo(at.dx + 2.5, at.dy + 1),
          line,
        );
      case 'done':
        canvas.drawCircle(at, 4, Paint()..color = color);
      default:
        canvas.drawCircle(at, 3.5, line..strokeWidth = 1.2);
    }
  }

  @override
  bool shouldRepaint(_SignPainter old) => old.sign != sign || old.color != color;
}

/// The conversation. New things come below `_split` and older ones above it, so that nothing one reads ever moves.
class Conversation extends StatefulWidget {
  const Conversation(this.pc, {super.key});
  final Pc pc;

  @override
  State<Conversation> createState() => ConversationState();
}

class ConversationState extends State<Conversation> {
  final _scroll = ScrollController();
  final _opened = Opened();
  final _above = GlobalKey(), _below = GlobalKey(), _end = GlobalKey();
  static const _middle = ValueKey('middle');

  /// The number of the first item below the middle.
  int _split = 0;

  /// Nothing was there yet: the first that comes belongs above the middle.
  bool _bare = true;
  int _turn = -1;
  bool _follows = true;

  /// A finger moves the page: a jump would take it out of its hand.
  bool _held = false;
  final _away = ValueNotifier(false);
  bool _asks = false;

  Pc get pc => widget.pc;

  @override
  void initState() {
    super.initState();
    pc.talk.addListener(_changed);
    _scroll.addListener(_scrolled);
    _changed();
  }

  @override
  void dispose() {
    pc.talk.removeListener(_changed);
    _scroll.dispose();
    _opened.dispose();
    _away.dispose();
    super.dispose();
  }

  void _changed() {
    if (_turn != pc.talk.turn || _bare) {
      _bare = pc.talk.items.isEmpty;
      _turn = pc.talk.turn;
      _opened.clear();
      _follows = true;
      _split = pc.talk.items.isEmpty ? 0 : (pc.talk.items.last['i'] as int) + 1;
      if (_scroll.hasClients) _scroll.jumpTo(0);
    }
    if (_follows) _down();
    if (mounted) setState(() {});
  }

  void _down() => WidgetsBinding.instance.addPostFrameCallback((_) {
    if (!mounted || !_follows || _held || !_scroll.hasClients) return;
    final end = _scroll.position.maxScrollExtent;
    if (_scroll.offset < end) {
      _scroll.jumpTo(end);
      // Only now it is known how high the last ones are.
      _down();
    }
  });

  void _scrolled() {
    final p = _scroll.position;
    // Only a finger leaves the end. New lines and the keyboard move the page too.
    // Up leaves it with the first pixel: a jump back to the end would end what the finger does.
    switch (p.userScrollDirection) {
      case ScrollDirection.forward:
        _follows = false;
      case ScrollDirection.reverse:
        _follows = p.pixels >= p.maxScrollExtent - 40;
      case ScrollDirection.idle:
    }
    _away.value = p.pixels < p.maxScrollExtent - 400;
    if (p.pixels <= p.minScrollExtent + 300) _earlier();
  }

  Future<void> _earlier() async {
    if (_asks || (pc.talk.first == 0 && pc.tab['earlier'] != true) || pc.talk.items.isEmpty) return;
    _asks = true;
    pc.talk.wantsEarlier();
    try {
      await pc.ask('earlier');
    } on Refused {
      // At the next try.
    }
    await Future<void>.delayed(const Duration(milliseconds: 700));
    _asks = false;
  }

  void toEnd() {
    _follows = true;
    if (_scroll.hasClients) _scroll.jumpTo(_scroll.position.maxScrollExtent);
    _down();
  }

  void _back(int item) => attempt(context, () => pc.ask('rewind', {'item': item}));

  @override
  Widget build(BuildContext context) {
    final s = context.skin, talk = pc.talk;
    final units = unitsOf(talk.items);
    final cut = units.indexWhere((u) => (u.first['i'] as int) >= _split);
    final above = cut < 0 ? units : units.sublist(0, cut), below = cut < 0 ? const <List<Json>>[] : units.sublist(cut);
    Widget unit(List<Json> u) => Padding(
      key: ValueKey(u.first['i']),
      padding: const EdgeInsets.symmetric(horizontal: 10),
      child: ListenableBuilder(
        listenable: Listenable.merge([_opened, pc.tab]),
        builder: (context, _) => Unit(u, pc: pc, opened: _opened, back: _back),
      ),
    );
    if (talk.items.isEmpty && talk.text.isEmpty) return _Welcome(pc);
    return Stack(children: [
      SelectionArea(
        child: Thumb(
          controller: _scroll,
          count: units.length,
          above: above.length,
          parts: (_above, _below, _end),
          child: NotificationListener<Notification>(
            onNotification: (n) {
              switch (n) {
                case ScrollStartNotification(depth: 0, :final dragDetails):
                  _held = dragDetails != null;
                case ScrollEndNotification(depth: 0):
                  _held = false;
                  if (_follows) _down();
                case ScrollMetricsNotification(depth: 0):
                  if (_follows) _down();
                  _away.value = n.metrics.pixels < n.metrics.maxScrollExtent - 400;
              }
              return false;
            },
            child: CustomScrollView(
              controller: _scroll,
              center: _middle,
              // The middle begins at the lower edge: what is above it fills the screen.
              anchor: 1,
              slivers: [
                if (talk.first > 0 || pc.tab['earlier'] == true)
                  const SliverToBoxAdapter(child: Padding(padding: EdgeInsets.all(14), child: Center(child: Busy()))),
                SliverList.builder(key: _above, itemCount: above.length, itemBuilder: (_, n) => unit(above[above.length - 1 - n])),
                SliverPadding(
                  key: _middle,
                  padding: EdgeInsets.zero,
                  sliver: SliverList.builder(key: _below, itemCount: below.length, itemBuilder: (_, n) => unit(below[n])),
                ),
                SliverToBoxAdapter(child: KeyedSubtree(key: _end, child: _live(s))),
              ],
            ),
          ),
        ),
      ),
      ValueListenableBuilder(
        valueListenable: _away,
        builder: (_, away, _) => away
            ? Positioned(right: 12, bottom: 8, child: Press('Latest', toEnd, color: s.accent, small: true, icon: Icons.arrow_downward))
            : const SizedBox(),
      ),
    ]);
  }

  /// What Claude writes right now, and how long the last turn took.
  Widget _live(Skin s) => ListenableBuilder(
    listenable: pc.tab,
    builder: (context, _) {
      final talk = pc.talk, thinks = pc.tab['detail'] != 'Normal';
      final worked = pc.tab['worked'] as int?;
      final text = talk.text.isEmpty ? null : Markdown(talk.text);
      return Padding(
        padding: const EdgeInsets.fromLTRB(10, 0, 10, 12),
        child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
          if (thinks && talk.thinking.isNotEmpty) Text(talk.thinking, style: s.body.copyWith(color: s.dim)),
          if (text != null) Padding(padding: const EdgeInsets.symmetric(vertical: 5), child: s.terminal ? Beside('●', s.strong, text) : text),
          if (worked != null && worked > 0 && pc.tab['busy'] != true)
            Padding(
              padding: const EdgeInsets.only(top: 6),
              child: Text('${s.terminal ? '✻ ' : ''}Worked for ${span(worked)}', style: s.small),
            ),
        ]),
      );
    },
  );
}

/// Where in the conversation one is. Flutter's own bar goes by the height of all items, which it only guesses until they were
/// on screen: it jumps with each better guess. This one goes by their numbers: from the first item in sight to the last.
class Thumb extends StatefulWidget {
  const Thumb({super.key, required this.controller, required this.count, required this.above, required this.parts, required this.child});
  final ScrollController controller;

  /// All items, and how many of them are in the list that grows upwards.
  final int count, above;

  /// The lists above and below the middle, and what comes after them.
  final (GlobalKey, GlobalKey, GlobalKey) parts;
  final Widget child;

  @override
  State<Thumb> createState() => ThumbState();
}

class ThumbState extends State<Thumb> with SingleTickerProviderStateMixin {
  late final _shows = AnimationController(vsync: this, duration: const Duration(milliseconds: 250));
  final _box = GlobalKey();
  Timer? _hides;

  @override
  void initState() {
    super.initState();
    widget.controller.addListener(_moved);
  }

  @override
  void dispose() {
    widget.controller.removeListener(_moved);
    _hides?.cancel();
    _shows.dispose();
    super.dispose();
  }

  void _moved() {
    if (!widget.controller.hasClients || widget.controller.position.userScrollDirection == ScrollDirection.idle) return;
    _shows.value = 1;
    _hides?.cancel();
    _hides = Timer(const Duration(milliseconds: 700), () => _shows.reverse());
  }

  /// 0 at the start, 1 at the end. Null: all of it is in sight, or nothing is known. Only after the layout.
  double? place() {
    final page = _box.currentContext?.findRenderObject();
    if (page is! RenderBox || !page.hasSize) return null;
    final height = page.size.height, all = widget.count + 1;
    double? top, bottom;
    void item(RenderBox box, int number) {
      if (!box.hasSize || box.size.height <= 0) return;
      final from = box.localToGlobal(Offset.zero, ancestor: page).dy, to = from + box.size.height;
      if (from <= 0 && to > 0) top = number - from / box.size.height;
      if (from < height && to >= height) bottom = number + (height - from) / box.size.height;
      if (number == 0 && from > 0) top = 0;
      if (number == all - 1 && to < height) bottom = all.toDouble();
    }

    // What is out of sight has no true place. `visible` is also true for the billionth of a pixel that rounding leaves.
    bool seen(RenderSliver part) => (part.geometry?.paintExtent ?? 0) > 0.01;
    void list(GlobalKey key, int Function(int) number) {
      final list = key.currentContext?.findRenderObject();
      if (list is! RenderSliverMultiBoxAdaptor || !seen(list)) return;
      for (var box = list.firstChild; box != null; box = list.childAfter(box)) {
        item(box, number(list.indexOf(box)));
      }
    }

    list(widget.parts.$1, (n) => widget.above - 1 - n);
    list(widget.parts.$2, (n) => widget.above + n);
    final end = widget.parts.$3.currentContext?.findRenderObject();
    final RenderObject? last = end?.parent;
    if (end is RenderBox && last is RenderSliver && seen(last)) item(end, all - 1);
    final (from, to) = (top, bottom ?? (top == null ? null : all.toDouble()));
    if (from == null || to == null) return null;
    final rest = from + all - to;
    return rest <= 0 ? null : (from / rest).clamp(0, 1);
  }

  @override
  Widget build(BuildContext context) => Stack(key: _box, fit: StackFit.expand, children: [
    widget.child,
    IgnorePointer(
      child: RepaintBoundary(
        child: CustomPaint(painter: _ThumbPainter(this, context.skin.dim, Listenable.merge([widget.controller, _shows]))),
      ),
    ),
  ]);
}

class _ThumbPainter extends CustomPainter {
  _ThumbPainter(this.of, this.color, Listenable moves) : super(repaint: moves);
  final ThumbState of;
  final Color color;

  @override
  void paint(Canvas canvas, Size size) {
    final shown = of._shows.value;
    if (shown == 0) return;
    final place = of.place();
    if (place == null) return;
    const wide = 4.0, long = 48.0;
    final at = Offset(size.width - wide - 2, 2 + place * (size.height - long - 4));
    canvas.drawRRect(
      RRect.fromRectAndRadius(at & const Size(wide, long), const Radius.circular(2)),
      Paint()..color = color.withValues(alpha: 0.7 * shown),
    );
  }

  @override
  bool shouldRepaint(_ThumbPainter old) => true;
}

/// An empty conversation: where we are, and the way to go on.
class _Welcome extends StatelessWidget {
  const _Welcome(this.pc);
  final Pc pc;

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: Listenable.merge([pc.tab, pc.problem, pc.reach]),
    builder: (context, _) {
      final s = context.skin, t = pc.tab;
      final why = pc.problem.value;
      if (why != null || t['name'] == null || t['opening'] == true) {
        return Center(
          child: Column(mainAxisSize: MainAxisSize.min, children: [
            Figure(mood: pc.reach.value == Reach.there ? 'Waiting' : 'Offline', size: 150),
            const SizedBox(height: 14),
            if (why != null)
              Padding(padding: const EdgeInsets.symmetric(horizontal: 24), child: Text(why, style: s.body, textAlign: TextAlign.center)),
          ]),
        );
      }
      final last = t.list('saved').where((c) => c['elsewhere'] != true).firstOrNull;
      final chatting = t['chatting'] == true;
      return Center(
        child: SingleChildScrollView(
          padding: const EdgeInsets.all(18),
          child: Column(mainAxisSize: MainAxisSize.min, children: [
            Figure(mood: '${t['mood'] ?? 'Idle'}', size: 150),
            const SizedBox(height: 18),
            Text(chatting ? 'Chat with Claude' : 'What should Claude do in ${t['name']}?', style: s.head, textAlign: TextAlign.center),
            if (!chatting) Text('${t['folder']}', style: s.small, textAlign: TextAlign.center),
            const SizedBox(height: 14),
            if (last != null)
              Press('Go on with: ${last['title']} (${ago(last['changed'] as int)})',
                  () => attempt(context, () => pc.ask('resume', {'id': last['id']}))),
          ]),
        ),
      );
    },
  );
}
