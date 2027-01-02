/// The message field, the buttons under it, and the line with model and permissions.
library;

import 'dart:async';
import 'dart:convert';

import 'package:file_picker/file_picker.dart';
import 'package:image_picker/image_picker.dart';
import 'package:material_ui/material_ui.dart';

import 'look.dart';
import 'parts.dart';
import 'pc.dart';

/// Something that fits what is being typed.
class Pick {
  const Pick(this.name, this.about, this.put, this.from, this.to);
  final String name, about, put;

  /// What of the text it replaces.
  final int from, to;
}

/// The `@word` in which the cursor stands: where it begins, and the word.
(int, String)? mention(String text, int cursor) {
  if (cursor < 0 || cursor > text.length) return null;
  final before = text.substring(0, cursor);
  final at = before.lastIndexOf('@');
  if (at < 0 || at > 0 && !RegExp(r'\s').hasMatch(before[at - 1])) return null;
  final word = before.substring(at + 1);
  return RegExp(r'[\s"]').hasMatch(word) ? null : (at, word);
}

class Field extends StatefulWidget {
  const Field(this.pc, {super.key, required this.sent});
  final Pc pc;

  /// A message went out: the conversation goes to its end.
  final VoidCallback sent;

  @override
  State<Field> createState() => _FieldState();
}

class _FieldState extends State<Field> {
  final _text = TextEditingController();
  final _focus = FocusNode();
  late Draft _draft;
  List<Pick> _picks = [];
  Timer? _later;
  int _asked = 0;
  bool _sends = false;
  bool _loads = false;

  Pc get pc => widget.pc;

  @override
  void initState() {
    super.initState();
    _take();
    pc.key.addListener(_other);
    _text.addListener(_typed);
  }

  @override
  void dispose() {
    _later?.cancel();
    pc.key.removeListener(_other);
    _draft.removeListener(_outside);
    _text.dispose();
    _focus.dispose();
    super.dispose();
  }

  void _take() {
    _draft = pc.draft..addListener(_outside);
    _text.text = _draft.text;
  }

  /// Another tab has another message.
  void _other() {
    _draft.removeListener(_outside);
    setState(() {
      _picks = [];
      _take();
    });
  }

  /// Something was put into the message from elsewhere.
  void _outside() {
    if (_text.text != _draft.text) {
      _text.value = TextEditingValue(text: _draft.text, selection: TextSelection.collapsed(offset: _draft.text.length));
    }
    setState(() {});
  }

  void _typed() {
    final was = _draft.text.trim().isEmpty;
    _draft.text = _text.text;
    if (was != _draft.text.trim().isEmpty) setState(() {});
    _look();
  }

  /// Commands behind `/`, files and agents behind `@`.
  void _look() {
    final text = _text.text;
    _later?.cancel();
    if (text.startsWith('/') && !RegExp(r'\s').hasMatch(text)) {
      final typed = text.substring(1).toLowerCase();
      final all = [
        for (final g in pc.tab.list('commands'))
          for (final e in (g['all'] as List).cast<Json>())
            if ('${e['name']}'.toLowerCase().contains(typed)) e,
      ];
      final seen = <String>{};
      all.retainWhere((e) => seen.add('${e['name']}'));
      int rank(Json e) => '${e['name']}'.toLowerCase().startsWith(typed) ? 0 : 1;
      all.sort((a, b) => rank(a) - rank(b));
      return _show([
        for (final e in all.take(30))
          Pick('/${e['name']} ${e['hint'] ?? ''}', '${e['about'] ?? ''}'.split('\n').first, '/${e['name']} ', 0, text.length),
      ]);
    }
    final m = mention(text, _text.selection.baseOffset);
    if (m == null) return _show([]);
    final (at, word) = m;
    _later = Timer(const Duration(milliseconds: 180), () async {
      final n = ++_asked;
      try {
        final files = (await pc.ask('files', {'text': word}) as List).cast<Json>();
        if (!mounted || n != _asked || _text.text != text) return;
        final agents = [
          for (final a in (pc.tab['agent_names'] as List? ?? const []).cast<String>())
            if ('agent-$a'.toLowerCase().contains(word.toLowerCase()))
              Pick('agent-$a', 'Agent', '@agent-$a ', at, at + 1 + word.length),
        ];
        _show([
          for (final f in files) Pick('${f['name']}', '', '${f['put']} ', at, at + 1 + word.length),
          ...agents,
        ]);
      } on Refused {
        _show([]);
      }
    });
  }

  void _show(List<Pick> all) {
    if (all.isEmpty && _picks.isEmpty) return;
    setState(() => _picks = all);
  }

  void _pick(Pick p) {
    final text = _text.text;
    final to = p.to.clamp(p.from, text.length);
    _text.value = TextEditingValue(
      text: text.replaceRange(p.from, to, p.put),
      selection: TextSelection.collapsed(offset: p.from + p.put.length),
    );
    _show([]);
  }

  Future<void> _send() async {
    final draft = _draft;
    if (draft.empty || _sends) return;
    setState(() => _sends = true);
    final ok = await attempt(context, () => pc.ask('say', {
      'text': draft.text,
      'pictures': [for (final p in draft.pictures) base64Encode(p)],
    }));
    if (ok) {
      draft.clear();
      widget.sent();
    }
    if (mounted) setState(() => _sends = false);
  }

  Future<void> _add() async {
    final what = await choose<String>(context, 'Add file', const [
      ('camera', 'Take a picture', ''),
      ('pictures', 'Pictures', ''),
      ('files', 'Files', 'They are copied to the PC, and Claude reads them there. Up to 15 MB each'),
    ], null);
    if (what == null || !mounted) return;
    final draft = _draft;
    if (what == 'files') {
      final files = await FilePicker.pickFiles();
      if (files.isEmpty || !mounted) return;
      setState(() => _loads = true);
      await attempt(context, () async {
        for (final f in files) {
          if ((await f.length() ?? 0) > 15000000) throw Refused('${f.name} is too big: 15 MB is the most');
          final v = await pc.ask('upload', {'name': f.name, 'data': base64Encode(await f.readAsBytes())}) as Json;
          draft.add('${v['put']} ');
        }
      });
      if (mounted) setState(() => _loads = false);
      return;
    }
    // As big as Claude looks at them; more would only take longer.
    const side = 2000.0;
    const quality = 88;
    final got = what == 'camera'
        ? [await ImagePicker().pickImage(source: ImageSource.camera, maxWidth: side, maxHeight: side, imageQuality: quality)]
        : await ImagePicker().pickMultiImage(maxWidth: side, maxHeight: side, imageQuality: quality, limit: 10);
    for (final x in got.nonNulls) {
      if (draft.pictures.length < 10) draft.pictures.add(await x.readAsBytes());
    }
    draft.changed();
  }

  Future<void> _timer() async {
    if (_draft.empty) return tell(context, 'Write the message first, then set its time');
    if (_draft.pictures.isNotEmpty && pc.tab['timed_pictures'] != true) {
      return tell(context, 'To send pictures later, update Claude HUD on the PC first');
    }
    final when = await showDialog<Json>(context: context, builder: (_) => const _When());
    if (when == null || !mounted) return;
    final draft = _draft;
    final message = {'text': draft.text, 'pictures': [for (final p in draft.pictures) base64Encode(p)], ...when};
    if (await attempt(context, () => pc.ask('timed', message))) draft.clear();
  }

  /// A button with its warning above it.
  Widget _warned(Skin s, String? warning, Widget button) => warning == null
      ? button
      : Column(mainAxisSize: MainAxisSize.min, children: [Text(warning, style: s.small.copyWith(color: s.warn)), button]);

  Future<void> _auto(Json m) async {
    if (m['key'] == 'pilot' && pc.tab['auto'] != 'pilot') {
      final s = context.skin;
      final yes = await sure(context, 'Are you sure?', [
        ('AC-AutoPilot never stops by itself while there is work.', s.warn),
        ('It commits, pushes and merges by itself, and can use up your 5-hour and weekly limits.', null),
        ('Of your TODOs it only takes Fresh and Expired ones, not Old ones.', null),
      ], 'Yes, turn it on', color: s.warn);
      if (!yes || !mounted) return;
    }
    await attempt(context, () => pc.ask('auto', {'value': m['key']}));
  }

  Future<void> _helpers(bool on) async {
    if (!on) {
      await attempt(context, () => pc.ask('agents', {'on': false}));
      return;
    }
    final s = context.skin;
    final yes = await sure(context, 'Are you sure?', [
      ('"Get it done!" can use a massive amount of tokens.', s.warn),
      ('Claude then starts as many helper agents as the work allows, each with its own context. Your 5-hour and weekly limits '
          'can run out much sooner. It stays on in this project until you switch it off.', null),
    ], 'Yes, turn it on', color: s.warn);
    if (yes && mounted) await attempt(context, () => pc.ask('agents', {'on': true}));
  }

  Future<void> _cleanup() async {
    final s = context.skin;
    final yes = await sure(context, 'Clean up this project?', [
      ('Claude looks for unused assets, temporary leftovers, build output, dead code and outdated docs in this project, and shows '
          'you a list. Only what you tick there is deleted.', null),
      ("It is deleted for good. What is not in git can't be brought back.", s.warn),
      ('In a large project the search can use a good part of your plan.', null),
    ], 'Look for files');
    if (yes && mounted) await attempt(context, () => pc.ask('cleanup'));
  }

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: Listenable.merge([pc.tab, pc.reach]),
    builder: (context, _) {
      final s = context.skin, t = pc.tab;
      final busy = t['busy'] == true;
      return Column(crossAxisAlignment: CrossAxisAlignment.stretch, mainAxisSize: MainAxisSize.min, children: [
        if (_picks.isNotEmpty) Flexible(child: _menu(s)),
        if (_draft.pictures.isNotEmpty) _pictures(s),
        if (t['suggestion'] is String && _draft.empty && !busy)
          Padding(
            padding: const EdgeInsets.fromLTRB(10, 4, 10, 2),
            child: Align(
              alignment: Alignment.centerLeft,
              child: Press('${t['suggestion']}', () => _draft.set('${t['suggestion']}'), small: true, about: 'Puts this in the message field'),
            ),
          ),
        // Where the keyboard leaves little room, it is this that gets lower, and scrolls.
        Flexible(child: _box(s, busy)),
        const SizedBox(height: 6),
        _buttons(s, busy),
        StateLine(pc),
      ]);
    },
  );

  Widget _box(Skin s, bool busy) {
    final field = TextField(
      controller: _text,
      focusNode: _focus,
      style: s.body,
      minLines: 1,
      maxLines: 7,
      keyboardType: TextInputType.multiline,
      textCapitalization: TextCapitalization.sentences,
      decoration: InputDecoration(
        isDense: true,
        contentPadding: const EdgeInsets.symmetric(horizontal: 10, vertical: 11),
        hintText: !busy
            ? 'Message Claude. / commands, @ files'
            : pc.tab['idle_send'] == true
            ? 'Add something. Claude gets it when idle'
            : 'Add something. Claude reads it after the current step',
        hintMaxLines: 1,
      ),
    );
    final can = !_draft.empty && !_sends && pc.reach.value == Reach.there;
    final send = Padding(
      padding: const EdgeInsets.fromLTRB(4, 3, 3, 3),
      child: _sends
          ? const Padding(padding: EdgeInsets.all(10), child: Busy(size: 18))
          : Press('Send', can ? _send : null, color: s.accent),
    );
    if (s.terminal) {
      // Two lines, and the text between them.
      return Container(
        decoration: BoxDecoration(border: Border.symmetric(horizontal: BorderSide(color: s['rule']))),
        child: Row(crossAxisAlignment: CrossAxisAlignment.end, children: [
          Padding(padding: const EdgeInsets.fromLTRB(8, 11, 0, 11), child: Text('❯', style: s.body.copyWith(color: s.dim))),
          Expanded(child: field),
          send,
        ]),
      );
    }
    return Container(
      margin: const EdgeInsets.symmetric(horizontal: 10),
      decoration: s.boxed(s.deep, s.line),
      child: Row(crossAxisAlignment: CrossAxisAlignment.end, children: [Expanded(child: field), send]),
    );
  }

  Widget _buttons(Skin s, bool busy) {
    final t = pc.tab;
    final chatting = t['chatting'] == true, agents = t['agents'] == true;
    Widget apart() => Container(width: 1.5, height: 20, color: s.line, margin: const EdgeInsets.symmetric(horizontal: 6));
    Widget gap(Widget w) => Padding(padding: const EdgeInsets.symmetric(horizontal: 3), child: w);
    return SingleChildScrollView(
      scrollDirection: Axis.horizontal,
      padding: const EdgeInsets.symmetric(horizontal: 7),
      // The buttons stay in one line where a warning stands above one of them.
      child: Row(crossAxisAlignment: CrossAxisAlignment.end, children: [
        // What stops Claude is always in sight.
        if (busy)
          gap(Press('Stop', () => attempt(context, () => pc.ask('stop')), color: s.bad, small: true, about: 'Claude stops what it does'))
        else if (t['goes_on'] == true)
          gap(Press('Continue', () => attempt(context, () => pc.ask('go_on')), color: s.accent, small: true, about: 'Claude goes on')),
        gap(Press('', _loads ? null : _add, icon: Icons.attach_file, small: true, about: 'Add file')),
        gap(Press('', _timer, icon: Icons.alarm, small: true, about: 'Send this at a set time')),
        apart(),
        for (final m in t.list('autos'))
          gap(_warned(s, const {'compact': 'Stops After Task!', 'run': 'Stops When Done!', 'pilot': 'Never Stops!'}[m['key']],
              Press('${m['name']}', () => _auto(m), on: m['key'] == t['auto'], small: true, about: '${m['about']}'))),
        apart(),
        gap(_warned(s, 'Burns Tokens!',
            Press('Get it done!', () => _helpers(!agents), on: agents, small: true, about: 'Claude uses many helper agents'))),
        // Not on an older PC. Grey while there is nothing to compact.
        if (t['can_compact'] is bool)
          gap(Press('Compact', t['can_compact'] == true ? () => attempt(context, () => pc.ask('compact')) : null,
              small: true, about: 'Claude compacts this conversation, with the instructions the AC modes use')),
        if (!chatting)
          gap(Press('Cleanup', _cleanup, small: true,
              about: 'Claude looks for files this project no longer needs. Nothing is deleted before you tick it')),
      ]),
    );
  }

  Widget _menu(Skin s) => Container(
    margin: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
    constraints: const BoxConstraints(maxHeight: 220),
    decoration: s.boxed(s.card, s.line),
    child: Material(
      type: MaterialType.transparency,
      child: ListView(shrinkWrap: true, padding: const EdgeInsets.symmetric(vertical: 4), children: [
        for (final p in _picks)
          InkWell(
            onTap: () => _pick(p),
            child: Padding(
              padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 7),
              child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
                Text(p.name, style: s.body, maxLines: 1, overflow: TextOverflow.ellipsis),
                if (p.about.isNotEmpty) Text(p.about, style: s.small, maxLines: 1, overflow: TextOverflow.ellipsis),
              ]),
            ),
          ),
      ]),
    ),
  );

  Widget _pictures(Skin s) => SizedBox(
    height: 76,
    child: ListView(scrollDirection: Axis.horizontal, padding: const EdgeInsets.fromLTRB(10, 4, 10, 4), children: [
      for (final (n, p) in _draft.pictures.indexed)
        Padding(
          padding: const EdgeInsets.only(right: 8),
          child: Stack(children: [
            Image.memory(p, height: 68, cacheHeight: 200),
            Positioned(
              right: 0,
              top: 0,
              child: Press('', () {
                _draft.pictures.removeAt(n);
                _draft.changed();
              }, icon: Icons.close, small: true, about: 'Leave this picture out'),
            ),
          ]),
        ),
    ]),
  );
}

/// When a message goes out.
class _When extends StatefulWidget {
  const _When();

  @override
  State<_When> createState() => _WhenState();
}

class _WhenState extends State<_When> {
  final _when = TextEditingController();

  @override
  void dispose() {
    _when.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final s = context.skin;
    return AlertDialog(
      title: Text('Send this message later', style: s.head),
      content: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.start, children: [
        Container(
          decoration: s.boxed(s.deep, s.line),
          padding: const EdgeInsets.symmetric(horizontal: 10),
          child: TextField(
            controller: _when,
            autofocus: true,
            style: s.body,
            decoration: const InputDecoration(hintText: '15m, 2h, 18:30, tomorrow 7:00'),
          ),
        ),
        const SizedBox(height: 8),
        Wrap(spacing: 6, runSpacing: 6, children: [
          for (final t in const ['15m', '30m', '1h', '2h', '5h']) Press(t, () => _when.text = t, small: true),
        ]),
        const SizedBox(height: 8),
        Text('The time is that of the PC, and Claude HUD has to be open there.', style: s.small),
      ]),
      actions: [
        Press('Cancel', () => Navigator.pop(context)),
        Press('Set timer', () => Navigator.pop(context, {'when': _when.text}), color: s.accent),
      ],
    );
  }
}

/// Model and permissions, as the last line on the PC. A tap changes them.
class StateLine extends StatelessWidget {
  const StateLine(this.pc, {super.key});
  final Pc pc;

  static (String, String) mode(String mode) => switch (mode) {
    'auto' => ('⏵⏵ auto mode on', 'warn'),
    'acceptEdits' => ('⏵⏵ accept edits on', 'admin'),
    'plan' => ('⏸ plan mode on', 'bar_ahead'),
    'bypassPermissions' => ('⏵⏵ bypass permissions on', 'bad'),
    'default' => ('asks before it acts', 'dim'),
    _ => ('⏵⏵ $mode on', 'dim'),
  };

  @override
  Widget build(BuildContext context) {
    final s = context.skin, t = pc.tab;
    final model = t['model'] as String?, now = t['mode'] as String?;
    final shells = t.list('tasks').where((k) => !'${k['kind']}'.contains('agent')).length;
    final more = shells > 0 ? '$shells shell${shells == 1 ? '' : 's'}' : null;
    final List<(String, Color)> parts = s.terminal
        ? [
            if (now != null) (mode(now).$1, s[mode(now).$2]),
            if (more != null) (more, s['bar_ahead']),
            if (model != null) (model, s.dim),
          ]
        : [
            if (model != null) (model, s.dim),
            if (now != null) ('permissions: $now', s.dim),
            if (more != null) (more, s.dim),
          ];
    if (parts.isEmpty) parts.add(('Model and permissions', s.dim));
    // Drawn as the buttons are, with an arrow: nobody guesses that a plain line can be tapped.
    return Padding(
      padding: const EdgeInsets.fromLTRB(12, 4, 12, 6),
      child: Align(
        alignment: Alignment.centerLeft,
        child: Semantics(
          container: true,
          button: true,
          child: Material(
            // Another look begins anew, as with `Press`.
            key: ValueKey(s.look),
            animationDuration: Duration.zero,
            color: s['button'],
            shape: s.box(s['edge']),
            clipBehavior: Clip.antiAlias,
            child: InkWell(
              onTap: () => showModalBottomSheet<void>(context: context, isScrollControlled: true, builder: (_) => Choices(pc)),
              splashColor: s['pressed'],
              highlightColor: s['pressed'].withValues(alpha: 0.6),
              child: Padding(
                padding: const EdgeInsets.fromLTRB(9, 7, 5, 7),
                child: Row(mainAxisSize: MainAxisSize.min, children: [
                  Flexible(
                    child: Text.rich(
                      TextSpan(children: [
                        for (final (n, (text, color)) in parts.indexed)
                          TextSpan(text: '${n == 0 ? '' : '  ·  '}$text', style: TextStyle(color: color)),
                      ]),
                      style: s.small,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                    ),
                  ),
                  const SizedBox(width: 4),
                  Icon(Icons.arrow_drop_up, size: 18, color: s.text),
                ]),
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// Model, effort, permissions and how much of the steps is shown.
class Choices extends StatelessWidget {
  const Choices(this.pc, {super.key});
  final Pc pc;

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: pc.tab,
    builder: (context, _) {
      final s = context.skin, t = pc.tab;
      final models = t.list('models');
      final chosen = models.where((m) => m['value'] == t['chosen_model']).firstOrNull;
      final efforts = ((chosen ?? models.firstOrNull)?['efforts'] as List? ?? const []).cast<String>();
      final modes = (t['modes'] as List? ?? const []).cast<String>();
      Widget part(String title, List<Widget> all, [String note = '']) => Padding(
        padding: const EdgeInsets.only(bottom: 14),
        child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
          Text(title, style: s.body.copyWith(color: s.dim)),
          const SizedBox(height: 6),
          Wrap(spacing: 6, runSpacing: 6, children: all),
          if (note.isNotEmpty) Padding(padding: const EdgeInsets.only(top: 5), child: Text(note, style: s.small)),
        ]),
      );
      Widget one(String what, String value, String name, Object? now, [String? about]) =>
          Press(name, () => attempt(context, () => pc.ask(what, {'value': value})), on: value == now, small: true, about: about);
      return SafeArea(
        child: SingleChildScrollView(
          padding: const EdgeInsets.all(14),
          child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, mainAxisSize: MainAxisSize.min, children: [
            Text('This project', style: s.head),
            const FadingLine(),
            if (models.isEmpty)
              Padding(
                padding: const EdgeInsets.only(bottom: 12),
                child: Text('Claude tells its models once it runs here. Send a message first.', style: s.body),
              ),
            if (models.isNotEmpty)
              part('Model', [
                for (final m in models) one('model', '${m['value']}', '${m['name']}', t['chosen_model'], m['about'] as String?),
              ]),
            if (efforts.isNotEmpty) part('Effort', [for (final e in efforts) one('effort', e, e, t['effort'])]),
            if (modes.isNotEmpty)
              part('Permissions', [for (final m in modes) one('mode', m, m, t['mode'])],
                  'A mode in which Claude asks less can only be switched on at the PC.'),
            part('Steps', [for (final d in const ['Normal', 'Thinking', 'Everything']) one('detail', d, d, t['detail'])]),
          ]),
        ),
      );
    },
  );
}
