/// What stands between the conversation and the message field: questions of Claude, work in the background, the state.
library;

import 'dart:async';
import 'dart:math';

import 'package:material_ui/material_ui.dart';

import 'look.dart';
import 'items.dart';
import 'md.dart';
import 'parts.dart';
import 'pc.dart';

/// Comes and goes with the work, and never takes more than its part of the screen.
class Passing extends StatelessWidget {
  const Passing(this.pc, {super.key, this.question, this.most});
  final Pc pc;

  /// Has the focus while something is written on a question card.
  final FocusNode? question;

  /// More than its usual part of the screen, while that is so.
  final double? most;

  /// Whether the list of queued messages is open, by the PC line.
  static final _queue = Expando<ValueNotifier<bool>>();

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: Listenable.merge([pc.tab, _queue[pc] ??= ValueNotifier(false)]),
    builder: (context, _) {
      final t = pc.tab;
      final open = _queue[pc]!;
      final waiting = t.list('waiting'), timed = t.list('timed');
      // Several would cover the conversation: one line stands for them until it is tapped.
      final many = waiting.length + timed.length > 1;
      final ask = t['ask'] as Json?, rewind = t['rewind'] as Json?;
      final all = [
        if (ask != null)
          Focus(
            focusNode: question,
            canRequestFocus: false,
            skipTraversal: true,
            child: Asked(key: ValueKey(ask['id']), pc: pc, ask: ask, more: (t['asks'] as int? ?? 1) - 1),
          ),
        if (rewind != null) Rewind(pc, rewind),
        for (final task in t.list('tasks')) _task(context, task),
        if (t.list2('questions').isNotEmpty || (t['answered'] as List? ?? const []).isNotEmpty)
          _later(context, t.list2('questions')),
        if (many) _queued(context, open, waiting.length + timed.length, timed.where((m) => m['problem'] != null).length),
        if (!many || open.value) ...[
          for (final m in waiting) _waiting(context, m),
          for (final m in timed) _timed(context, m),
        ],
        if (t['busy'] == true) Status(pc),
      ];
      if (all.isEmpty) return const SizedBox();
      return ConstrainedBox(
        constraints: BoxConstraints(maxHeight: most ?? MediaQuery.sizeOf(context).height * 0.55),
        child: SingleChildScrollView(
          padding: const EdgeInsets.fromLTRB(10, 6, 10, 2),
          child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
            for (final w in all) Padding(padding: const EdgeInsets.only(bottom: 5), child: w),
          ]),
        ),
      );
    },
  );

  Widget _row(List<Widget> before, Widget text, List<Widget> after) => Row(children: [
    ...before,
    Expanded(child: text),
    for (final a in after) Padding(padding: const EdgeInsets.only(left: 6), child: a),
  ]);

  Widget _line(BuildContext context, String text, [String small = '', Color? color]) {
    final s = context.skin;
    return Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
      Text(text, style: s.body.copyWith(color: color ?? s.dim), maxLines: 2, overflow: TextOverflow.ellipsis),
      if (small.isNotEmpty) Text(small, style: s.small.copyWith(color: s.accent), maxLines: 1, overflow: TextOverflow.ellipsis),
    ]);
  }

  Widget _task(BuildContext context, Json t) {
    final stopping = t['stopping'] == true;
    return _row(
      const [Busy(), SizedBox(width: 8)],
      _line(context, '${t['about']}'),
      [
        Press(stopping ? 'Stopping' : 'Stop', stopping ? null : () => attempt(context, () => pc.ask('stop_task', {'id': t['id']})),
            small: true, about: 'Stop ${t['about']}'),
      ],
    );
  }

  /// What Claude wants to ask when there is time.
  Widget _later(BuildContext context, List<String> all) {
    final waits = pc.tab['ask_idle'] == true;
    final given = (pc.tab['answered'] as List? ?? const []).length;
    final line = [
      if (all.isNotEmpty) all.length == 1 ? '1 question for later' : '${all.length} questions for later',
      if (given > 0) '$given answered, waiting for Claude',
    ].join(', ');
    void open() => Navigator.of(context).push(MaterialPageRoute<void>(builder: (_) => Later(pc)));
    return Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
      GestureDetector(onTap: open, child: _line(context, line)),
      if (all.isNotEmpty) ...[
        const SizedBox(height: 4),
        Wrap(spacing: 6, runSpacing: 6, children: [
          Press('Ask me now', open, color: context.skin.accent, small: true, about: 'Answer before Claude asks'),
          Press('Ask me when idle', () => attempt(context, () => pc.ask('ask_idle', {'on': !waits})),
              on: waits, color: context.skin.accent, small: true, about: 'Claude asks them once it has finished everything'),
        ]),
      ],
    ]);
  }

  Widget _queued(BuildContext context, ValueNotifier<bool> open, int all, int failed) {
    final s = context.skin;
    return Semantics(
      button: true,
      expanded: open.value,
      child: InkWell(
        onTap: () => open.value = !open.value,
        child: Padding(
          padding: const EdgeInsets.symmetric(vertical: 8),
          child: Row(children: [
            Icon(open.value ? Icons.arrow_drop_down : Icons.arrow_right, size: 18, color: s.accent),
            Expanded(
              child: Text(
                '$all messages wait to be sent${failed > 0 ? ', $failed not sent' : ''}',
                style: s.body.copyWith(color: failed > 0 ? s.warn : s.text),
              ),
            ),
          ]),
        ),
      ),
    );
  }

  /// A message, and how many pictures go with it.
  String _with(Json m) {
    final pictures = m['pictures'] as int? ?? 0;
    return '${m['text']}${pictures > 0 ? ' [$pictures picture${pictures == 1 ? '' : 's'}]' : ''}'.trim();
  }

  /// Sent, but Claude has not read it yet.
  Widget _waiting(BuildContext context, Json m) {
    return Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
      _line(context, _with(m), 'Not sent yet', context.skin.text),
      const SizedBox(height: 4),
      Wrap(spacing: 6, children: [
        Press('Send now', () => attempt(context, () => pc.ask('send_now')), small: true, about: 'Claude stops and reads it at once'),
        if (m['edit'] == true)
          Press('Edit', () => attempt(context, () => pc.ask('take_back', {'uuid': m['uuid']})),
              small: true, about: 'Back into the message field'),
      ]),
    ]);
  }

  Widget _timed(BuildContext context, Json m) {
    final problem = m['problem'] as String?;
    void does(String what) => attempt(context, () => pc.ask(what, {'id': m['id']}));
    return Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
      _line(context, _with(m), problem == null ? '${m['when']}' : 'Not sent: $problem', context.skin.text),
      const SizedBox(height: 4),
      Wrap(spacing: 6, runSpacing: 4, children: [
        // Only those that wait for Claude to be idle, and only where there is another to change places with.
        if (m['up'] == true || m['down'] == true) ...[
          Press('▲', m['up'] == true ? () => does('timed_up') : null, small: true, about: 'Goes out earlier'),
          Press('▼', m['down'] == true ? () => does('timed_down') : null, small: true, about: 'Goes out later'),
        ],
        Press('Send now', () => does('timed_now'), small: true, about: 'Does not wait for the time'),
        Press('Delete', () => does('timed_drop'), small: true, about: 'It is not sent'),
      ]),
    ]);
  }
}

extension on Part {
  List<String> list2(String key) => (all[key] as List? ?? const []).cast<String>();
}

/// What Claude does now, and for how long.
class Status extends StatefulWidget {
  const Status(this.pc, {super.key});
  final Pc pc;

  @override
  State<Status> createState() => _StatusState();
}

class _StatusState extends State<Status> {
  late final Timer _timer = Timer.periodic(const Duration(seconds: 1), (_) => setState(() {}));

  @override
  void initState() {
    super.initState();
    _timer;
  }

  @override
  void dispose() {
    _timer.cancel();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final s = context.skin, t = widget.pc.tab;
    final since = widget.pc.since;
    final time = since == null ? 0 : max(0, DateTime.now().difference(since).inSeconds);
    final doing = '${t['doing'] ?? ''}'.replaceAll(RegExp(r'…$'), '');
    return Row(children: [
      Figure(mood: '${t['mood'] ?? 'Idle'}', size: 38),
      const SizedBox(width: 10),
      Expanded(
        child: Text.rich(
          TextSpan(children: [
            if (!s.terminal) TextSpan(text: '${clock(time)}  ', style: TextStyle(color: s.dim)),
            TextSpan(text: s.terminal ? '$doing… ' : doing, style: TextStyle(color: s.terminal ? s.accent : s.tone('${t['mood_tone']}'))),
            if (s.terminal) TextSpan(text: '(${span(time)})', style: TextStyle(color: s.dim)),
          ]),
          style: s.body,
          maxLines: 2,
          overflow: TextOverflow.ellipsis,
        ),
      ),
    ]);
  }
}

/// Claude asks for something. All of it is in sight, and yes means only this once.
/// What was picked and written for a question, kept while another tab is looked at.
class _Draft {
  _Draft(int questions)
      : picks = [for (var n = 0; n < questions; n++) <int>{}],
        other = [for (var n = 0; n < questions; n++) TextEditingController()];

  /// By the PC line, then by the id of the question.
  static final kept = Expando<Map<Object?, _Draft>>();

  final reason = TextEditingController();
  final List<Set<int>> picks;
  final List<TextEditingController> other;
  bool hidden = false;
}

class Asked extends StatefulWidget {
  const Asked({super.key, required this.pc, required this.ask, required this.more});
  final Pc pc;
  final Json ask;
  final int more;

  @override
  State<Asked> createState() => _AskedState();
}

class _AskedState extends State<Asked> {
  late final List<Json> _questions = (widget.ask['questions'] as List? ?? const []).cast<Json>();
  late final Map<Object?, _Draft> _kept = _Draft.kept[widget.pc] ??= {};
  late final _draft = _kept[widget.ask['id']] ??= _Draft(_questions.length);
  TextEditingController get _reason => _draft.reason;
  List<Set<int>> get _picks => _draft.picks;
  List<TextEditingController> get _other => _draft.other;
  bool _sends = false;

  /// Claude has not asked it yet.
  bool get _ahead => '${widget.ask['id']}'.startsWith('later:');

  /// Out of the way, so that the conversation can be read. What was picked and written stays.
  bool get _hidden => _draft.hidden;

  void _hide(bool yes) {
    FocusManager.instance.primaryFocus?.unfocus();
    setState(() => _draft.hidden = yes);
  }

  Future<void> _answer(String value, [Json more = const {}]) async {
    setState(() => _sends = true);
    await attempt(context, () async {
      await widget.pc.ask('answer', {'id': widget.ask['id'], 'value': value, ...more});
      _kept.remove(widget.ask['id']);
    });
    if (mounted) setState(() => _sends = false);
  }

  List<Json> _options(int n) => (_questions[n]['options'] as List? ?? const []).cast<Json>();

  String _answerTo(int n) {
    final options = _options(n), other = _other[n].text.trim();
    final picked = _picks[n].toList()..sort();
    return [for (final p in picked) '${options[p]['label']}', if (other.isNotEmpty) other].join(', ');
  }

  @override
  Widget build(BuildContext context) {
    final s = context.skin, ask = widget.ask;
    final title = s.head.copyWith(color: s.warn, fontSize: s.size + 1.5);
    final about = ask['about'] as String?;
    if (_hidden) {
      return Box(
        line: s.warn,
        child: Row(children: [
          Expanded(child: Text('Claude waits for your answer', style: s.body.copyWith(color: s.warn))),
          const SizedBox(width: 8),
          Press('Show', () => _hide(false), small: true),
        ]),
      );
    }
    final inside = switch (ask['kind']) {
      'questions' => _asks(s, title),
      'form' => [
        Text('A server asks for something', style: title),
        if (about != null) Text(about, style: s.body),
        Text('This form can only be filled in on the PC.', style: s.body.copyWith(color: s.dim)),
        const SizedBox(height: 8),
        Wrap(children: [Press('Deny', _sends ? null : () => _answer('no'), color: s.bad)]),
      ],
      'plan' => [
        Text('Start with this plan?', style: title),
        const SizedBox(height: 4),
        Markdown('${ask['plan']}'),
        ..._yesOrNo(s, 'Approve', 'Keep planning'),
      ],
      _ => [
        Text('Allow ${ask['tool']}?', style: title),
        if (about != null) Text(about, style: s.body.copyWith(color: s.dim)),
        ..._fields(s),
        ..._yesOrNo(s, 'Allow', 'Deny'),
      ],
    };
    return Box(
      line: s.warn,
      child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
        if (!_ahead)
          Align(
            alignment: Alignment.centerRight,
            child: Press('Hide', () => _hide(true), small: true, about: 'Hide the question to read the conversation'),
          ),
        ...inside,
        if (widget.more > 0)
          Padding(
            padding: const EdgeInsets.only(top: 6),
            child: Text('${widget.more} more after this', style: s.small),
          ),
      ]),
    );
  }

  /// Each letter of it: nobody can allow what they can't see.
  List<Widget> _fields(Skin s) {
    final fields = {for (final f in (widget.ask['fields'] as List? ?? const []).cast<List<dynamic>>()) '${f[0]}': '${f[1]}'};
    final old = fields['old_string'], now = fields['new_string'];
    return [
      for (final MapEntry(:key, :value) in fields.entries)
        if (old == null || now == null || (key != 'old_string' && key != 'new_string')) ...[
          const SizedBox(height: 4),
          Text(key, style: s.small),
          SelectableText(value, style: s.mono),
        ],
      if (old != null && now != null) ...[const SizedBox(height: 4), Diff(old, now)],
    ];
  }

  List<Widget> _yesOrNo(Skin s, String yes, String no) => [
    const SizedBox(height: 8),
    _field(s, _reason, 'Reason or what to do instead'),
    const SizedBox(height: 8),
    Row(children: [
      Expanded(child: Press(yes, _sends ? null : () => _answer('yes'), color: s.good)),
      const SizedBox(width: 10),
      Expanded(child: Press(no, _sends ? null : () => _answer('no', {'reason': _reason.text}), color: s.bad)),
    ]),
  ];

  Widget _field(Skin s, TextEditingController text, String hint, {VoidCallback? changed}) => Container(
    decoration: s.boxed(s.deep, s.line),
    padding: const EdgeInsets.symmetric(horizontal: 10),
    child: TextField(
      controller: text,
      style: s.body,
      minLines: 1,
      maxLines: 5,
      textCapitalization: TextCapitalization.sentences,
      decoration: InputDecoration(hintText: hint, isDense: true),
      onChanged: (_) => changed?.call(),
    ),
  );

  List<Widget> _asks(Skin s, TextStyle title) {
    final answers = [for (var n = 0; n < _questions.length; n++) _answerTo(n)];
    return [
      for (final (n, q) in _questions.indexed) ...[
        if (n > 0) const SizedBox(height: 14),
        Text('${q['question']}', style: title),
        const SizedBox(height: 4),
        for (final (i, o) in _options(n).indexed) _option(s, n, i, o, q['multiSelect'] == true),
        const SizedBox(height: 4),
        _field(s, _other[n], 'Something else', changed: () => setState(() {
          if (_questions[n]['multiSelect'] != true && _other[n].text.isNotEmpty) _picks[n].clear();
        })),
      ],
      const SizedBox(height: 10),
      Row(children: [
        Expanded(
          child: Press(
            'Answer',
            _sends || answers.any((a) => a.isEmpty) ? null : () => _answer('answers', {'answers': answers}),
            color: s.good,
          ),
        ),
        if (!_ahead) ...[
          const SizedBox(width: 10),
          Press("Don't answer", _sends ? null : () => _answer('no'), color: s.bad),
        ],
      ]),
    ];
  }

  Widget _option(Skin s, int n, int i, Json o, bool many) {
    final on = _picks[n].contains(i);
    final icon = many
        ? (on ? Icons.check_box : Icons.check_box_outline_blank)
        : (on ? Icons.radio_button_checked : Icons.radio_button_off);
    return Semantics(
      checked: on,
      child: InkWell(
        onTap: () => setState(() {
          if (many) {
            on ? _picks[n].remove(i) : _picks[n].add(i);
          } else {
            _picks[n]
              ..clear()
              ..add(i);
            _other[n].clear();
          }
        }),
        child: Padding(
          padding: const EdgeInsets.symmetric(vertical: 6),
          child: Row(crossAxisAlignment: CrossAxisAlignment.start, children: [
            Icon(icon, size: 20, color: on ? s.accent : s.dim),
            const SizedBox(width: 8),
            Expanded(
              child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
                Text('${o['label']}', style: s.body),
                if (o['description'] is String) Text(o['description'] as String, style: s.small),
              ]),
            ),
          ]),
        ),
      ),
    );
  }
}

/// The questions for later, to be answered before Claude asks them.
class Later extends StatelessWidget {
  const Later(this.pc, {super.key});
  final Pc pc;

  @override
  Widget build(BuildContext context) => Over(
    title: 'Questions for later',
    child: ListenableBuilder(
      listenable: pc.tab,
      builder: (context, _) {
        final s = context.skin, asks = pc.tab.list('later');
        final given = (pc.tab['answered'] as List? ?? const []).cast<List<dynamic>>();
        return ListView(padding: const EdgeInsets.all(10), children: [
          for (final a in asks)
            Padding(
              key: ValueKey(a['id']),
              padding: const EdgeInsets.only(bottom: 10),
              child: Asked(pc: pc, ask: a, more: 0),
            ),
          for (final g in given) Text('${g[0]}\nYour answer: ${g[1]}', style: s.small),
          if (asks.isEmpty && given.isEmpty) Text('None waits', style: s.small),
        ]);
      },
    ),
  );
}

/// Go back to before a message.
class Rewind extends StatelessWidget {
  const Rewind(this.pc, this.rewind, {super.key});
  final Pc pc;
  final Json rewind;

  @override
  Widget build(BuildContext context) {
    final s = context.skin;
    final files = (rewind['files'] as List?)?.cast<String>();
    void go(String value) => attempt(context, () => pc.ask('rewind_choose', {'value': value}));
    return Box(
      line: s.warn,
      child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
        Text('Go back to before this message?', style: s.head.copyWith(color: s.warn, fontSize: s.size + 1.5)),
        Text('${rewind['text']}'.split('\n').first, style: s.body.copyWith(color: s.dim), maxLines: 1, overflow: TextOverflow.ellipsis),
        Text('${rewind['state']}', style: s.body),
        if (files != null) ...[
          for (final f in files.take(40)) Text(f, style: s.small),
          Text('Changes made by commands, or by hand to other files, stay as they are.', style: s.small),
        ],
        if (pc.tab.list('tasks').isNotEmpty)
          Text('Going back in the conversation ends the work in the background.', style: s.body.copyWith(color: s.warn)),
        const SizedBox(height: 8),
        if (rewind['ready'] == true)
          Wrap(spacing: 6, runSpacing: 6, children: [
            if (files != null)
              Press('Conversation and files', () => go('both'), about: 'Claude forgets what came after, and the files go back'),
            Press('Conversation only', () => go('talk'), about: 'Claude forgets what came after, the files stay as they are'),
            if (files != null) Press('Files only', () => go('files'), about: 'The files go back, Claude still knows what was said'),
            Press('Cancel', () => go('cancel')),
          ])
        else
          const Align(alignment: Alignment.centerLeft, child: Busy()),
      ]),
    );
  }
}

/// The usage bars: one line, and all of them after a tap. As `gauges.rs` and `plain.rs` draw them.
class Gauges extends StatelessWidget {
  const Gauges(this.pc, this.open, {super.key});
  final Pc pc;
  final ValueNotifier<bool> open;

  static String _short(Json r) => '${r['name']}'.split(' ').last;
  static List<(String, String)> _texts(Json r) =>
      [for (final t in (r['texts'] as List).cast<List<dynamic>>()) ('${t[0]}', '${t[1]}')];

  static Color _color(Skin s, Json r) {
    final tone = '${r['tone']}', texts = _texts(r);
    if (!s.terminal) return s.tone(tone);
    if (texts.isEmpty || texts.first.$1 == '–') return s.dim;
    final used = (r['used'] as num).toDouble();
    if (r['even'] != null) return s[switch (tone) { 'bad' => 'bar_bad', 'warn' => 'bar_warn', 'accent' => 'bar_ahead', _ => 'bar_good' }];
    return s[used >= 0.9 ? 'bar_bad' : used >= 0.7 ? 'bar_warn' : 'bar_good'];
  }

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: Listenable.merge([pc.tab, open]),
    builder: (context, _) {
      final s = context.skin, rows = pc.tab.list('bars');
      if (rows.isEmpty) return const SizedBox();
      final about = rows.map((r) => '${r['name']}: ${_texts(r).map((t) => t.$1).join('  ')}').join(', ');
      return Semantics(
        button: true,
        label: 'Usage. $about',
        excludeSemantics: true,
        child: InkWell(
          onTap: () => open.value = !open.value,
          child: Padding(
            padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 5),
            child: Row(children: [
              Icon(open.value ? Icons.arrow_drop_down : Icons.arrow_right, size: 18, color: s.accent),
              Expanded(child: open.value ? _card(s, rows) : _line(s, rows)),
            ]),
          ),
        ),
      );
    },
  );

  Widget _line(Skin s, List<Json> rows) => FittedBox(
    fit: BoxFit.scaleDown,
    alignment: Alignment.centerLeft,
    child: Text.rich(
      TextSpan(children: [
        for (final (n, r) in rows.indexed) ...[
          if (n > 0) TextSpan(text: ' | ', style: TextStyle(color: s.dim)),
          TextSpan(text: '${_short(r)} ', style: TextStyle(color: s.dim)),
          TextSpan(text: '${r['short']}', style: TextStyle(color: _color(s, r))),
        ],
      ]),
      style: s.body.copyWith(fontSize: 13.5),
    ),
  );

  Widget _card(Skin s, List<Json> rows) {
    final all = Column(children: [
      for (final r in rows)
        Tooltip(
          message: '${r['about']}',
          triggerMode: TooltipTriggerMode.longPress,
          child: SizedBox(
            height: 24,
            child: Row(children: [
              SizedBox(width: 64, child: Text(_short(r), style: s.body.copyWith(color: s.dim, fontSize: 13.5))),
              if (s.terminal) ...[
                if (r['even'] == null) Text('${_hashes((r['used'] as num).toDouble())} ', style: s.body.copyWith(color: _color(s, r), fontSize: 12.5)),
              ] else ...[
                SizedBox(width: 84, height: 14, child: CustomPaint(painter: _Bar(s, r))),
                const SizedBox(width: 10),
              ],
              Expanded(
                child: FittedBox(
                  fit: BoxFit.scaleDown,
                  alignment: Alignment.centerLeft,
                  child: Text.rich(
                    TextSpan(children: [
                      for (final (n, (text, tone)) in _texts(r).indexed)
                        TextSpan(text: '${n == 0 ? '' : '  '}$text', style: TextStyle(color: s.terminal ? (n == 0 ? _color(s, r) : s.dim) : s.tone(tone))),
                    ]),
                    style: s.body.copyWith(fontSize: 13.5),
                  ),
                ),
              ),
            ]),
          ),
        ),
    ]);
    if (s.terminal) return all;
    return Container(decoration: s.boxed(s.deep, s.line), padding: const EdgeInsets.fromLTRB(10, 4, 8, 4), child: all);
  }

  static String _hashes(double share) {
    final full = (share.clamp(0, 1) * 10).round();
    return '[${'#' * full}${'-' * (10 - full)}]';
  }
}

class _Bar extends CustomPainter {
  _Bar(this.s, this.r);
  final Skin s;
  final Json r;

  @override
  void paint(Canvas canvas, Size size) {
    final track = Rect.fromLTWH(0, 3, size.width, 8);
    final round = RRect.fromRectAndRadius(track, const Radius.circular(3));
    final used = (r['used'] as num).toDouble().clamp(0.0, 1.0), even = (r['even'] as num?)?.toDouble().clamp(0.0, 1.0);
    canvas.drawRRect(round, Paint()..color = s.card);
    void part(double from, double to, Color color) {
      if (to <= from) return;
      canvas
        ..save()
        ..clipRect(Rect.fromLTRB(from * size.width, 0, to * size.width, size.height))
        ..drawRRect(round, Paint()..color = color)
        ..restore();
    }

    final color = s.tone('${r['tone']}');
    if (even == null) {
      part(0, used, color);
    } else {
      part(0, used < even ? used : even, s['fill']);
      part(even, used, color);
    }
    canvas.drawRRect(round, Paint()
      ..color = s.line
      ..style = PaintingStyle.stroke);
    if (even != null) {
      canvas.drawLine(Offset(even * size.width, 0), Offset(even * size.width, 14), Paint()
        ..color = s.text
        ..strokeWidth = 2);
    }
  }

  @override
  bool shouldRepaint(_Bar old) => old.r != r || old.s != s;
}
