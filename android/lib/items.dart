/// The conversation: what the owner and Claude said, and each step. As `view.rs` and `plain.rs` draw it on the PC.
library;

import 'dart:convert';
import 'dart:typed_data';

import 'package:audioplayers/audioplayers.dart';
import 'package:file_picker/file_picker.dart';
import 'package:material_ui/material_ui.dart';

import 'look.dart';
import 'md.dart';
import 'parts.dart';
import 'pc.dart';
import 'video.dart';

/// Which steps are open. It stays while one scrolls.
class Opened extends ChangeNotifier {
  final _other = <String>{};

  /// `usual`: how it is until somebody touches it.
  bool isOpen(String id, {bool usual = false}) => _other.contains(id) != usual;

  void toggle(String id) {
    _other.contains(id) ? _other.remove(id) : _other.add(id);
    notifyListeners();
  }

  void clear() => _other.clear();
}

/// Items that are drawn as one: quiet steps with the same number.
List<List<Json>> unitsOf(List<Json> items) {
  final all = <List<Json>>[];
  for (final i in items) {
    final u = i['u'];
    if (u != null && all.isNotEmpty && all.last.first['u'] == u) {
      all.last.add(i);
    } else {
      all.add([i]);
    }
  }
  return all;
}

/// The steps of a run of work by their kind, as `plain::kinds`.
List<List<Json>> kindsOf(Iterable<Json> tools) {
  final all = <String, List<Json>>{};
  for (final t in tools) {
    final kind = switch (t['name']) {
      'PowerShell' => 'Bash',
      'Write' || 'MultiEdit' || 'NotebookEdit' => 'Edit',
      'Glob' => 'Grep',
      'Task' => 'Agent',
      final other => '$other',
    };
    (all[kind] ??= []).add(t);
  }
  return all.values.toList();
}

/// "Ran 2 shell commands, read 1 file", as `plain::told`.
String toldSteps(Iterable<String> names) {
  final kinds = <(String, String, String), int>{};
  for (final name in names) {
    final kind = switch (name) {
      'Bash' || 'PowerShell' => ('ran', 'shell command', 'shell commands'),
      'Read' => ('read', 'file', 'files'),
      'Edit' || 'Write' || 'MultiEdit' || 'NotebookEdit' => ('made', 'file edit', 'file edits'),
      'Grep' || 'Glob' => ('searched for', 'pattern', 'patterns'),
      'WebSearch' => ('searched the web', 'time', 'times'),
      'WebFetch' => ('fetched', 'page', 'pages'),
      'Agent' || 'Task' => ('ran', 'agent', 'agents'),
      _ => ('used', name, ''),
    };
    kinds[kind] = (kinds[kind] ?? 0) + 1;
  }
  final text = kinds.entries.map((e) {
    final (verb, one, many) = e.key;
    if (many.isEmpty) return e.value == 1 ? '$verb $one' : '$verb $one ${e.value} times';
    return '$verb ${e.value} ${e.value == 1 ? one : many}';
  }).join(', ');
  return text.isEmpty ? '' : text[0].toUpperCase() + text.substring(1);
}

/// The first lines, and how many more there are.
String few(String text, [int most = 3]) {
  final lines = text.trimRight().split('\n');
  final shown = lines.take(most).map((l) => l.length > 300 ? '${l.substring(0, 300)}…' : l).toList();
  if (lines.length > most) shown.add('… +${lines.length - most} lines');
  return shown.join('\n');
}

class Unit extends StatelessWidget {
  const Unit(this.items, {super.key, required this.pc, required this.opened, required this.back});
  final List<Json> items;
  final Pc pc;
  final Opened opened;

  /// Go back to before this message.
  final void Function(int item) back;

  @override
  Widget build(BuildContext context) {
    final detail = pc.tab['detail'];
    final normal = detail == 'Normal' || detail == null;
    final tools = items.where((i) => i['k'] == 'tool').toList();
    if (tools.length < 2 || detail == 'Everything') {
      final all = detail == 'Everything';
      final seen = items.where((i) => (!normal || i['k'] != 'thinking') && (all || i['hide'] != true)).toList();
      if (seen.isEmpty) return const SizedBox();
      return Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [for (final i in seen) _item(i)],
      );
    }
    // A line for each kind of work.
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        for (final these in kindsOf(tools))
          if (these.length == 1) _item(these.first) else _kind(context, these),
      ],
    );
  }

  Widget _kind(BuildContext context, List<Json> these) {
    final s = context.skin;
    final id = 'u${these.first['i']}';
    final open = opened.isOpen(id);
    final failed = these.where((t) => t['outcome'] == 'Failed').length;
    final title = '${toldSteps(these.map((t) => t['name'] as String))}${failed > 0 ? ' · $failed failed' : ''}';
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 4),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Fold(title: Text(title, style: s.body.copyWith(color: s.dim)), open: open, tap: () => opened.toggle(id)),
          if (open)
            Padding(
              padding: const EdgeInsets.only(left: 10),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [for (final i in these) _item(i)],
              ),
            )
          else
            for (final t in these)
              if ((t['pictures'] as int? ?? 0) > 0 || t['files'] != null) Sent(t, pc),
        ],
      ),
    );
  }

  Widget _item(Json i) => Padding(
    padding: const EdgeInsets.symmetric(vertical: 5),
    child: One(i, pc: pc, opened: opened, back: back),
  );
}

/// A title that opens and closes what is under it.
class Fold extends StatelessWidget {
  const Fold({super.key, required this.title, required this.open, required this.tap});
  final Widget title;
  final bool open;
  final VoidCallback tap;

  @override
  Widget build(BuildContext context) => Semantics(
    button: true,
    expanded: open,
    child: InkWell(
      onTap: tap,
      child: Padding(
        padding: const EdgeInsets.symmetric(vertical: 5),
        child: Row(
          children: [
            Icon(open ? Icons.arrow_drop_down : Icons.arrow_right, size: 20, color: context.skin.dim),
            Expanded(child: title),
          ],
        ),
      ),
    ),
  );
}

/// A mark at the left as in the terminal, and the rest beside it.
class Beside extends StatelessWidget {
  const Beside(this.mark, this.color, this.child, {super.key});
  final String mark;
  final Color color;
  final Widget child;

  @override
  Widget build(BuildContext context) => Row(
    crossAxisAlignment: CrossAxisAlignment.start,
    children: [
      SizedBox(width: 18, child: Text(mark, style: context.skin.body.copyWith(color: color))),
      Expanded(child: child),
    ],
  );
}

class One extends StatelessWidget {
  const One(this.item, {super.key, required this.pc, required this.opened, required this.back});
  final Json item;
  final Pc pc;
  final Opened opened;
  final void Function(int item) back;

  String get _text => item['text'] as String? ?? '';
  int get _at => item['i'] as int;

  /// A long block under its title, shut until it is tapped.
  List<Widget> _folded(BuildContext context, String title, Widget body, Color color, bool all) {
    final id = 'f$_at';
    final open = opened.isOpen(id, usual: all);
    return [
      Fold(
        title: Text(title, style: context.skin.body.copyWith(color: color), maxLines: 1, overflow: TextOverflow.ellipsis),
        open: open,
        tap: () => opened.toggle(id),
      ),
      if (open) body,
    ];
  }

  @override
  Widget build(BuildContext context) {
    final s = context.skin;
    final all = pc.tab['detail'] == 'Everything';
    switch (item['k']) {
      case 'user':
        final inside = Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            if (item['fold'] case final String title)
              ..._folded(context, title, Text(_text, style: s.body), s.accent, all)
            else if (_text.isNotEmpty)
              Text(_text, style: s.body.copyWith(color: s.terminal ? s.strong : null)),
            Pictures(item, pc),
            if (item['back'] == true)
              Align(
                alignment: Alignment.centerRight,
                child: InkWell(
                  onTap: () => back(_at),
                  child: Padding(
                    padding: const EdgeInsets.fromLTRB(12, 8, 4, 2),
                    child: Text('Go back to here', style: s.small.copyWith(color: s.accent)),
                  ),
                ),
              ),
          ],
        );
        if (s.terminal) {
          return Container(
            color: s['said'],
            padding: const EdgeInsets.symmetric(vertical: 3),
            child: Beside('❯', s.dim, inside),
          );
        }
        return Box(line: s.accent.withValues(alpha: 0.5), child: inside);
      case 'text':
        final proof = item['proof'] as String?;
        final Widget reply = proof == null || all
            ? Markdown(_text)
            : Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  Markdown(item['body'] as String),
                  ..._folded(context, 'proof', Markdown(proof), s.dim, false),
                ],
              );
        return s.terminal ? Beside('●', s.strong, reply) : reply;
      case 'thinking':
        final id = 'i$_at';
        final open = opened.isOpen(id, usual: all);
        final inside = Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Fold(
              title: Text(s.terminal ? 'Thinking…' : 'Thinking', style: s.body.copyWith(color: s.dim)),
              open: open,
              tap: () => opened.toggle(id),
            ),
            if (open) Text(_text, style: s.body.copyWith(color: s.dim)),
          ],
        );
        return s.terminal ? Beside('✻', s.dim, inside) : inside;
      case 'note':
        if (item['hide'] == true && !all) return const SizedBox();
        final said = Text(_text, style: (s.terminal ? s.body : s.small).copyWith(color: item['error'] == true ? s.bad : s.dim));
        if (item['fold'] case final String title) {
          return Column(crossAxisAlignment: CrossAxisAlignment.start, children: _folded(context, title, said, s.dim, all));
        }
        return said;
      case 'shell':
        final inside = Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text('! ${item['command']}', style: s.mono.copyWith(color: s.terminal ? s['bash'] : s.accent)),
            Text(item['runs'] == true ? 'Running' : 'Its output is on the PC', style: s.small),
          ],
        );
        return s.terminal ? inside : Box(line: s.accent.withValues(alpha: 0.3), child: inside);
      case 'tool':
        return Step(item, pc: pc, opened: opened, all: all);
      default:
        return Text('This is shown only on the PC. Update this app', style: s.small);
    }
  }
}

/// One step of Claude.
class Step extends StatelessWidget {
  const Step(this.item, {super.key, required this.pc, required this.opened, required this.all});
  final Json item;
  final Pc pc;
  final Opened opened;
  final bool all;

  String? _of(String key) => item[key] as String?;

  @override
  Widget build(BuildContext context) {
    final s = context.skin;
    final outcome = item['outcome'];
    final color = switch (outcome) {
      'Good' => s.good,
      'NotRun' => s.dim,
      _ => s.terminal && outcome == 'Running' ? s.dim : s.warn,
    };
    final id = 'i${item['i']}';
    final open = opened.isOpen(id, usual: all);
    final name = _of('name') ?? '', about = _of('about') ?? '';
    void tap() => opened.toggle(id);
    final body = open ? _whole(context) : _gist(context);
    final sent = Sent(item, pc);
    if (s.terminal) {
      final says = item['command'] != null && about.isNotEmpty && about != item['command'];
      final title = about.isEmpty ? name : (says ? about : '$name($about)');
      return Beside(
        '●',
        color,
        Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            InkWell(
              onTap: tap,
              child: SizedBox(
                width: double.infinity,
                child: Text(title, style: s.body.copyWith(color: s.strong), maxLines: open ? 4 : 1, overflow: TextOverflow.ellipsis),
              ),
            ),
            if (body.isNotEmpty) Beside('└', s.dim, Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: body)),
            sent,
          ],
        ),
      );
    }
    final mark = switch (outcome) {
      'Good' => '✔',
      'Failed' => '✖',
      'NotRun' => '–',
      _ => '…',
    };
    return Box(
      pad: const EdgeInsets.fromLTRB(2, 2, 8, 6),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Fold(
            open: open,
            tap: tap,
            title: Text.rich(
              TextSpan(children: [
                TextSpan(text: '$mark ', style: TextStyle(color: color)),
                TextSpan(text: '$name  ', style: TextStyle(color: s.accent)),
                TextSpan(text: about, style: TextStyle(color: s.dim)),
              ]),
              style: s.body,
              maxLines: open ? 4 : 1,
              overflow: TextOverflow.ellipsis,
            ),
          ),
          Padding(
            padding: const EdgeInsets.only(left: 8),
            child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [...body, sent]),
          ),
        ],
      ),
    );
  }

  Widget _quiet(BuildContext context, String text, [Color? color]) =>
      Text(text, style: context.skin.mono.copyWith(color: color ?? context.skin.dim));

  /// Before it is opened: a question with its answer, and what an agent at work is doing. The rest is behind the title.
  List<Widget> _gist(BuildContext context) {
    final answers = (item['answers'] as List?)?.cast<String>() ?? const [];
    final questions = (item['questions'] as List?)?.cast<Json>() ?? const [];
    return [
      for (final (n, q) in questions.indexed) ...[
        _quiet(context, few('${q['question']}')),
        if (n < answers.length && answers[n].isNotEmpty) _quiet(context, 'You: ${answers[n]}', context.skin.accent),
      ],
      if (item['outcome'] == 'Running')
        for (final line in (item['inner'] as List? ?? const [])) _quiet(context, '$line'),
    ];
  }

  List<Widget> _whole(BuildContext context) {
    final s = context.skin;
    final answers = (item['answers'] as List?)?.cast<String>() ?? const [];
    final questions = (item['questions'] as List?)?.cast<Json>() ?? const [];
    final result = _of('result') ?? '';
    return [
      for (final (n, q) in questions.indexed) ...[
        Text('${q['question']}', style: s.body.copyWith(color: s.strong)),
        for (final o in (q['options'] as List? ?? const []).cast<Json>())
          Text('${_chosen(n < answers.length ? answers[n] : '', '${o['label']}') ? '✔' : '•'} ${o['label']}',
              style: s.body.copyWith(color: _chosen(n < answers.length ? answers[n] : '', '${o['label']}') ? s.accent : s.dim)),
        if (n < answers.length && answers[n].isNotEmpty) Text('You: ${answers[n]}', style: s.body.copyWith(color: s.accent)),
        const SizedBox(height: 6),
      ],
      if (_of('plan') case final plan?) Markdown(plan),
      if (item['command'] != null) Code(_of('command')!),
      if (_of('new') case final now?) Diff(_of('old') ?? '', now),
      for (final line in (item['inner'] as List? ?? const [])) _quiet(context, '$line'),
      if (result.isNotEmpty && answers.isEmpty) ...[const SizedBox(height: 6), Code(result)],
      if (item['long'] == true)
        Align(
          alignment: Alignment.centerLeft,
          child: Padding(
            padding: const EdgeInsets.only(top: 6),
            child: Press('Show all of it', () => _showAll(context), small: true),
          ),
        ),
    ];
  }

  bool _chosen(String answer, String label) => label.isNotEmpty && (answer == label || answer.split(RegExp(', |\n')).contains(label) || answer.startsWith('$label, '));

  Future<void> _showAll(BuildContext context) => attempt(context, () async {
    final v = await pc.ask('more', {'what': 'whole', 'item': item['i']}) as Json;
    if (!context.mounted) return;
    final input = (v['input'] as Json? ?? {}).entries;
    await Navigator.of(context).push(MaterialPageRoute<void>(
      builder: (context) => Over(
        title: _of('name') ?? '',
        child: ListView(padding: const EdgeInsets.all(12), children: [
          for (final e in input) ...[
            Text(e.key, style: context.skin.small),
            Code(e.value is String ? e.value as String : const JsonEncoder.withIndent('  ').convert(e.value), high: 100000),
            const SizedBox(height: 10),
          ],
          if (v['result'] != null) ...[
            Text('Result', style: context.skin.small),
            Code('${v['result']}', high: 100000),
          ],
        ]),
      ),
    ));
  });
}

/// A page over the conversation, with a way back.
class Over extends StatelessWidget {
  const Over({super.key, required this.title, required this.child, this.actions = const []});
  final String title;
  final Widget child;
  final List<Widget> actions;

  @override
  Widget build(BuildContext context) {
    final s = context.skin;
    return Scaffold(
      body: SafeArea(
        child: Column(
          children: [
            Container(
              color: s['strip'],
              padding: const EdgeInsets.fromLTRB(4, 4, 10, 4),
              child: Row(children: [
                IconButton(
                  tooltip: 'Back to chat',
                  icon: Icon(Icons.arrow_back, color: s.accent),
                  onPressed: () => Navigator.pop(context),
                ),
                Expanded(child: Text(title, style: s.head, maxLines: 1, overflow: TextOverflow.ellipsis)),
                ...actions,
              ]),
            ),
            Divider(height: 1, color: s.line),
            Expanded(child: child),
          ],
        ),
      ),
    );
  }
}

/// The lines that went and came.
List<(String, String)> diffOf(String old, String now) {
  final a = old.isEmpty ? <String>[] : old.split('\n'), b = now.isEmpty ? <String>[] : now.split('\n');
  final all = <(String, String)>[];
  // Too much to compare: all of the old one, then all of the new one.
  if (a.length * b.length > 250000) {
    return [for (final l in a) ('-', l), for (final l in b) ('+', l)];
  }
  final same = List.generate(a.length + 1, (_) => Int32List(b.length + 1));
  for (var i = a.length - 1; i >= 0; i--) {
    for (var j = b.length - 1; j >= 0; j--) {
      same[i][j] = a[i] == b[j]
          ? same[i + 1][j + 1] + 1
          : (same[i + 1][j] >= same[i][j + 1] ? same[i + 1][j] : same[i][j + 1]);
    }
  }
  var (i, j) = (0, 0);
  while (i < a.length || j < b.length) {
    if (i < a.length && j < b.length && a[i] == b[j]) {
      all.add((' ', a[i]));
      i++;
      j++;
    } else if (i < a.length && (j == b.length || same[i + 1][j] >= same[i][j + 1])) {
      all.add(('-', a[i++]));
    } else {
      all.add(('+', b[j++]));
    }
  }
  return all;
}

class Diff extends StatelessWidget {
  const Diff(this.old, this.now, {super.key});
  final String old, now;

  @override
  Widget build(BuildContext context) => Lines(diffOf(old, now));
}

/// Changed lines in their colours.
class Lines extends StatelessWidget {
  const Lines(this.lines, {super.key});
  final List<(String, String)> lines;

  @override
  Widget build(BuildContext context) {
    final s = context.skin;
    return Container(
      width: double.infinity,
      constraints: const BoxConstraints(maxHeight: 360),
      decoration: s.boxed(s.deep, s.line),
      child: SingleChildScrollView(
        padding: const EdgeInsets.all(8),
        child: SingleChildScrollView(
          scrollDirection: Axis.horizontal,
          child: Text.rich(
            TextSpan(children: [
              for (final (n, (sign, line)) in lines.indexed)
                TextSpan(
                  text: '${n == 0 ? '' : '\n'}$sign $line',
                  style: TextStyle(color: switch (sign) { '-' => s.bad, '+' => s.good, _ => s.dim }),
                ),
            ]),
            style: s.mono,
          ),
        ),
      ),
    );
  }
}

/// Pictures of a message or a step, loaded when they are seen.
class Pictures extends StatelessWidget {
  const Pictures(this.item, this.pc, {super.key});
  final Json item;
  final Pc pc;

  @override
  Widget build(BuildContext context) {
    final many = item['pictures'] as int? ?? 0;
    if (many == 0) return const SizedBox();
    return Padding(
      padding: const EdgeInsets.only(top: 6),
      child: Wrap(spacing: 6, runSpacing: 6, children: [
        for (var n = 0; n < many; n++) Shown(pc: pc, item: item['i'] as int, n: n, what: 'picture'),
      ]),
    );
  }
}

/// The files Claude has sent: pictures to see, sounds to play, others to keep.
class Sent extends StatelessWidget {
  const Sent(this.item, this.pc, {super.key});
  final Json item;
  final Pc pc;

  static const _sounds = ['.wav', '.mp3', '.ogg', '.flac', '.m4a', '.aac', '.opus'];

  @override
  Widget build(BuildContext context) {
    final files = (item['files'] as List?)?.cast<Json>();
    if (files == null) return Pictures(item, pc);
    final s = context.skin, at = item['i'] as int;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        if (item['caption'] is String) Text(item['caption'] as String, style: s.body),
        for (final (n, f) in files.indexed)
          Padding(
            padding: const EdgeInsets.only(top: 6),
            child: f['video'] == true
                ? VideoTile(
                    pc: pc,
                    item: at,
                    n: n,
                    name: '${f['name']}',
                    picture: (open) => Shown(pc: pc, item: at, n: n, what: 'file', name: '${f['name']}', open: open),
                  )
                : f['picture'] == true
                ? Shown(pc: pc, item: at, n: n, what: 'file', name: '${f['name']}')
                : Row(children: [
                    if (_sounds.any('${f['name']}'.toLowerCase().endsWith)) ...[
                      Sound(pc: pc, item: at, n: n, name: '${f['name']}'),
                      const SizedBox(width: 6),
                    ],
                    Flexible(child: Press('${f['name']}', () => _keep(context, pc, at, n), icon: Icons.download, small: true)),
                  ]),
          ),
      ],
    );
  }
}

Future<Uint8List> _bytes(Pc pc, String what, int item, int n, {bool small = false}) async {
  final v = await pc.ask('more', {'what': what, 'item': item, 'nth': n, if (small) 'small': true}) as Json;
  return base64Decode(v['data'] as String);
}

Future<void> _keep(BuildContext context, Pc pc, int item, int n) => attempt(context, () async {
  final v = await pc.ask('more', {'what': 'file', 'item': item, 'nth': n}) as Json;
  final name = '${v['name']}';
  await FilePicker.saveFile(fileName: name, bytes: base64Decode(v['data'] as String));
});

/// One picture, small. Only a tap loads all of it.
class Shown extends StatefulWidget {
  const Shown({super.key, required this.pc, required this.item, required this.n, required this.what, this.name, this.open});

  /// What a tap does, instead of showing this one alone.
  final VoidCallback? open;
  final Pc pc;
  final int item, n;
  final String what;
  final String? name;

  /// So many of the last ones stay in memory.
  static final _kept = <String, Uint8List>{};

  @override
  State<Shown> createState() => _ShownState();
}

class _ShownState extends State<Shown> {
  late String _id;
  Uint8List? _data;
  String? _why;

  @override
  void initState() {
    super.initState();
    _load();
  }

  @override
  void didUpdateWidget(Shown old) {
    super.didUpdateWidget(old);
    if (old.item != widget.item || old.n != widget.n) _load();
  }

  Future<void> _load() async {
    final id = _id = '${widget.pc.key.value} ${widget.pc.tab['session']} ${widget.item} ${widget.what} ${widget.n}';
    _data = Shown._kept[id];
    _why = null;
    if (_data != null) return;
    try {
      final data = await _bytes(widget.pc, widget.what, widget.item, widget.n, small: true);
      Shown._kept[id] = data;
      if (Shown._kept.length > 100) Shown._kept.remove(Shown._kept.keys.first);
      if (mounted && id == _id) setState(() => _data = data);
    } on Refused catch (e) {
      if (mounted && id == _id) setState(() => _why = e.why);
    }
  }

  @override
  Widget build(BuildContext context) {
    final s = context.skin, data = _data;
    if (_why != null) {
      return GestureDetector(onTap: () => setState(() { _load(); }), child: Text('${_why!}. Tap to try again', style: s.small));
    }
    if (data == null) return const Padding(padding: EdgeInsets.all(16), child: Busy());
    return GestureDetector(
      onTap: widget.open ?? () => Navigator.of(context).push(MaterialPageRoute<void>(builder: (_) => _Large(widget, data))),
      child: ConstrainedBox(
        constraints: const BoxConstraints(maxHeight: 140),
        child: Image.memory(
          data,
          errorBuilder: (_, _, _) => Text("This picture can't be shown here", style: s.small),
        ),
      ),
    );
  }
}

/// All of a picture. Until it is there, the small one.
class _Large extends StatefulWidget {
  const _Large(this.of, this.small);
  final Shown of;
  final Uint8List small;

  @override
  State<_Large> createState() => _LargeState();
}

class _LargeState extends State<_Large> {
  Uint8List? _data;
  String? _why;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    _why = null;
    final of = widget.of;
    try {
      final data = await _bytes(of.pc, of.what, of.item, of.n);
      if (mounted) setState(() => _data = data);
    } on Refused catch (e) {
      if (mounted) setState(() => _why = e.why);
    }
  }

  @override
  Widget build(BuildContext context) {
    final s = context.skin, data = _data, name = widget.of.name;
    return Over(
      title: name ?? 'Picture',
      actions: [
        if (data != null)
          Press('Save', () => FilePicker.saveFile(fileName: name ?? 'picture.png', bytes: data), small: true)
        else if (_why == null)
          const Busy(),
      ],
      child: Column(children: [
        if (_why != null)
          Padding(
            padding: const EdgeInsets.all(10),
            child: Row(children: [
              Expanded(child: Text(_why!, style: s.small)),
              Press('Try again', () => setState(() { _load(); }), small: true),
            ]),
          ),
        Expanded(
          child: InteractiveViewer(
            maxScale: 8,
            child: SizedBox.expand(
              child: Image.memory(
                data ?? widget.small,
                fit: BoxFit.contain,
                gaplessPlayback: true,
                errorBuilder: (_, _, _) => Center(child: Text("This picture can't be shown here", style: s.small)),
              ),
            ),
          ),
        ),
      ]),
    );
  }
}

class Sound extends StatefulWidget {
  const Sound({super.key, required this.pc, required this.item, required this.n, required this.name});
  final Pc pc;
  final int item, n;
  final String name;

  @override
  State<Sound> createState() => _SoundState();
}

class _SoundState extends State<Sound> {
  AudioPlayer? _player;
  bool _plays = false;

  @override
  void dispose() {
    _player?.dispose();
    super.dispose();
  }

  Future<void> _tap() async {
    if (_plays) {
      await _player?.stop();
      if (mounted) setState(() => _plays = false);
      return;
    }
    await attempt(context, () async {
      final data = await _bytes(widget.pc, 'file', widget.item, widget.n);
      if (!mounted) return;
      final player = _player ??= AudioPlayer()
        ..onPlayerComplete.listen((_) => mounted ? setState(() => _plays = false) : null);
      await player.play(BytesSource(data));
      if (mounted) setState(() => _plays = true);
    });
  }

  @override
  Widget build(BuildContext context) =>
      Press('', _tap, icon: _plays ? Icons.stop : Icons.play_arrow, color: context.skin.accent, small: true, about: 'Play ${widget.name}');
}

/// All pictures and sounds of the conversation: small ones in one column at the right, the oldest on top as on the PC,
/// and at the left the one that was tapped, in full. Nothing is loaded in full before a tap.
class Assets extends StatefulWidget {
  const Assets(this.pc, {super.key, required this.shown, required this.zoomed, required this.leave});
  final Pc pc;

  /// Whether the panel is on screen. The list is asked for anew each time it comes.
  final bool shown;

  /// Says that the large picture is zoomed: then a finger moves it, and does not close the panel.
  final ValueChanged<bool> zoomed;
  final VoidCallback leave;

  @override
  State<Assets> createState() => _AssetsState();
}

class _AssetsState extends State<Assets> {
  List<Json>? _all;
  String? _why;

  /// The one at the left, and all of it once it is here.
  Json? _at;
  Uint8List? _data;
  String? _no;
  String _of = '';
  final _view = TransformationController();

  Pc get pc => widget.pc;

  String get _conversation => '${pc.key.value} ${pc.tab['session']}';

  static String _id(Json a) => '${a['item']} ${a['what']} ${a['nth']}';

  static bool _picture(Json a) => a['sound'] != true && a['video'] != true;

  @override
  void initState() {
    super.initState();
    _of = _conversation;
    pc.tab.addListener(_changed);
    _load();
  }

  @override
  void didUpdateWidget(Assets old) {
    super.didUpdateWidget(old);
    if (widget.shown && !old.shown) _load();
  }

  @override
  void dispose() {
    pc.tab.removeListener(_changed);
    _view.dispose();
    super.dispose();
  }

  /// Another conversation: nothing of this one stays.
  void _changed() {
    if (_conversation == _of) return;
    setState(() {
      _of = _conversation;
      _all = _at = null;
      _data = null;
    });
    widget.zoomed(false);
    if (widget.shown) _load();
  }

  Future<void> _load() async {
    final of = _conversation;
    _why = null;
    try {
      final all = await pc.ask('assets') as List;
      if (mounted && of == _conversation) setState(() => _all = all.cast<Json>());
    } on Refused catch (e) {
      if (mounted && of == _conversation) setState(() => _why = e.why);
    }
  }

  Future<void> _tap(Json a) async {
    _view.value = Matrix4.identity();
    widget.zoomed(false);
    setState(() {
      _at = a;
      _data = null;
      _no = null;
    });
    // A video and a sound are fetched by their own buttons.
    if (!_picture(a)) return;
    try {
      final data = await _bytes(pc, '${a['what']}', a['item'] as int, a['nth'] as int);
      if (mounted && identical(_at, a)) setState(() => _data = data);
    } on Refused catch (e) {
      if (mounted && identical(_at, a)) setState(() => _no = e.why);
    }
  }

  Widget _small(Skin s, Json a) {
    final item = a['item'] as int, n = a['nth'] as int, name = a['name'] as String?;
    final on = _at != null && _id(_at!) == _id(a);
    return Padding(
      padding: const EdgeInsets.only(bottom: 6),
      child: GestureDetector(
        behavior: HitTestBehavior.opaque,
        onTap: () => _tap(a),
        child: Container(
          key: ValueKey('tile ${_id(a)}'),
          constraints: const BoxConstraints(minHeight: 60),
          padding: const EdgeInsets.all(2),
          decoration: s.boxed(s.card, on ? s.accent : s.line),
          alignment: Alignment.center,
          child: a['sound'] == true
              ? Column(mainAxisSize: MainAxisSize.min, children: [
                  Icon(Icons.music_note, color: s.accent),
                  Text('$name', style: s.small, maxLines: 2, overflow: TextOverflow.ellipsis, textAlign: TextAlign.center),
                ])
              : Stack(alignment: Alignment.center, children: [
                  Shown(
                    key: ValueKey('$_of ${_id(a)}'),
                    pc: pc,
                    item: item,
                    n: n,
                    what: '${a['what']}',
                    name: name,
                    open: () => _tap(a),
                  ),
                  if (a['video'] == true) IgnorePointer(child: Icon(Icons.play_circle, color: s.accent)),
                ]),
        ),
      ),
    );
  }

  Widget _large(Skin s) {
    Widget says(String text) =>
        Center(child: Padding(padding: const EdgeInsets.all(10), child: Text(text, style: s.small, textAlign: TextAlign.center)));
    final a = _at;
    if (a == null) return says('Tap a picture at the right');
    final item = a['item'] as int, n = a['nth'] as int, name = a['name'] as String?;
    if (a['sound'] == true) {
      return Center(
        child: Column(mainAxisSize: MainAxisSize.min, children: [
          Sound(key: ValueKey(_id(a)), pc: pc, item: item, n: n, name: '$name'),
          const SizedBox(height: 6),
          Text('$name', style: s.small, textAlign: TextAlign.center),
        ]),
      );
    }
    if (a['video'] == true) {
      return Center(
        child: VideoTile(
          key: ValueKey(_id(a)),
          pc: pc,
          item: item,
          n: n,
          name: '$name',
          picture: (open) => Shown(pc: pc, item: item, n: n, what: 'file', name: name, open: open),
        ),
      );
    }
    if (_no != null) {
      return Column(mainAxisAlignment: MainAxisAlignment.center, children: [
        says(_no!),
        Press('Try again', () => _tap(a), small: true),
      ]);
    }
    // Until it is there, the small one.
    final data = _data, picture = data ?? Shown._kept['$_of ${a['item']} ${a['what']} ${a['nth']}'];
    return Stack(children: [
      if (picture != null)
        InteractiveViewer(
          key: ValueKey('large ${_id(a)}'),
          transformationController: _view,
          maxScale: 8,
          onInteractionEnd: (_) => widget.zoomed(_view.value.getMaxScaleOnAxis() > 1.01),
          child: SizedBox.expand(
            child: Image.memory(
              picture,
              fit: BoxFit.contain,
              gaplessPlayback: true,
              errorBuilder: (_, _, _) => says("This picture can't be shown here"),
            ),
          ),
        ),
      if (data == null) const Center(child: Busy()),
      if (data != null)
        Positioned(
          left: 6,
          bottom: 6,
          child: Press('Save', () => FilePicker.saveFile(fileName: name ?? 'picture.png', bytes: data), small: true),
        ),
    ]);
  }

  @override
  Widget build(BuildContext context) {
    final s = context.skin, all = _all;
    return SafeArea(
      child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
        Row(children: [
          const SizedBox(width: 10),
          Expanded(child: Text('Pictures and sounds', style: s.head)),
          IconButton(tooltip: 'Close', icon: Icon(Icons.close, color: s.dim), onPressed: widget.leave),
        ]),
        const FadingLine(),
        Expanded(
          child: _why != null
              ? Padding(padding: const EdgeInsets.all(10), child: Text(_why!, style: s.small))
              : all == null
              ? const Center(child: Busy())
              : all.isEmpty
              ? Center(child: Text('This conversation has none yet', style: s.small))
              : Row(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
                  Expanded(child: _large(s)),
                  VerticalDivider(width: 1, color: s.line),
                  SizedBox(
                    width: 104,
                    // From the bottom: it opens at the newest.
                    child: ListView.builder(
                      reverse: true,
                      padding: const EdgeInsets.all(6),
                      itemCount: all.length,
                      itemBuilder: (context, i) => _small(s, all[all.length - 1 - i]),
                    ),
                  ),
                ]),
        ),
      ]),
    );
  }
}
