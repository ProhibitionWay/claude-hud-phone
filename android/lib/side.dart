/// The side panel: conversations, TODO list, Live Queue, who shows what Claude does, and the four buttons. And the commands.
library;

import 'dart:async';

import 'package:material_ui/material_ui.dart';

import 'global.dart';
import 'items.dart';
import 'look.dart';
import 'pages.dart';
import 'parts.dart';
import 'pc.dart';
import 'update.dart';
import 'working.dart';

class Side extends StatelessWidget {
  const Side(this.pc, {super.key, required this.leave, required this.commands});
  final Pc pc;

  /// Closes the panel, where it lies over the conversation.
  final VoidCallback leave;
  final VoidCallback commands;

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: Listenable.merge([pc.tab, pc.hub, pc.pcs, pc.reach, pc.chatsShut, pc.newsSeen]),
    builder: (context, _) {
      final s = context.skin, t = pc.tab;
      final name = '${t['name'] ?? (pc.key.value == null ? 'Claude HUD' : '')}';
      final here = pc.key.value != null, reach = pc.reach.value;
      final queue = t['queue'] as Json? ?? const {};
      final waits = [...(queue['at_work'] as List? ?? const []), ...(queue['waiting'] as List? ?? const [])];
      final changes = Press('Changes', here ? () => _go(context, Changes(pc)) : null, about: 'All changed files since the last commit');
      final command = Press('Commands', here ? commands : null, about: 'Every command of Claude, by a tap');
      // A PC before v0.89.0 has no such page.
      final project = t['settings'] == true;
      Widget both(Widget a, Widget b) => Row(children: [Expanded(child: a), const SizedBox(width: 6), Expanded(child: b)]);
      final settings = Press('Settings', () => _go(context, Settings(pc)), small: true);
      final version = Text('Claude HUD ${pc.hub['version'] ?? ''}', style: s.small);
      final mood = Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
        // What the PC said last is old by then.
        if (reach != Reach.there)
          Text(reach == Reach.calling ? 'Connecting' : 'Not connected', style: s.body.copyWith(color: s.dim))
        else
          Text('${t['mood_name'] ?? 'Ready'}', style: s.body.copyWith(color: s.tone('${t['mood_tone'] ?? 'accent'}'))),
        if (reach == Reach.there && '${t['more'] ?? ''}'.isNotEmpty) Text('${t['more']}', style: s.small),
      ]);
      return SafeArea(
        child: Padding(
          padding: const EdgeInsets.fromLTRB(10, 8, 10, 8),
          child: LayoutBuilder(builder: (context, room) {
            // On a short screen, as an unfolded phone, what stands below the lists takes less, so that they can be read.
            final low = room.maxHeight < 760;
            final figure = Figure(mood: reach == Reach.there ? '${t['mood'] ?? 'Idle'}' : 'Offline', size: low ? 44 : 104);
            return Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
              if (pc.pcs.value.length > 1) Pcs(pc),
              Row(children: [
                Expanded(child: Text(name, style: s.head, maxLines: 1, overflow: TextOverflow.ellipsis)),
                LookForUpdates(pc.updates),
              ]),
              const FadingLine(),
              if (here)
                both(
                  Press('New chat', () => _do(context, () => pc.ask('new_chat')), icon: Icons.add, small: true),
                  Press('Search', () => _go(context, Search(pc)), icon: Icons.search, small: true),
                ),
              // Not on an older PC, and not where it is switched off there.
              if (pc.hub['global'] case final Map<String, dynamic> global) ...[
                const SizedBox(height: 4),
                Press(global['new'] == true ? 'Global Chat · new' : 'Global Chat', () => _go(context, GlobalChat(pc)),
                    on: global['new'] == true, small: true, icon: Icons.public, about: 'A public chat for everybody who has Claude HUD'),
              ],
              const SizedBox(height: 4),
              Expanded(child: here ? _lists(context, s) : const SizedBox()),
              if (pc.hub.list('news').any((n) => (n['number'] as int) > pc.newsSeen.value)) News(pc),
              if (waits.isNotEmpty) Queue(pc, most: low ? 90 : 170),
              Divider(height: 12, color: s.line),
              Row(children: [
                figure,
                const SizedBox(width: 12),
                Expanded(child: low ? Column(crossAxisAlignment: CrossAxisAlignment.start, children: [mood, version]) : mood),
                if (low) settings,
              ]),
              Divider(height: 12, color: s.line),
              both(changes, command),
              const SizedBox(height: 6),
              if (low)
                Row(children: [
                  Expanded(child: Press('Pictures', here ? () => _go(context, Gallery(pc)) : null, about: 'Pictures and sounds: all that this conversation has')),
                  if (project) ...[
                    const SizedBox(width: 6),
                    Expanded(child: Press('Project settings', here ? () => _go(context, ProjectSettings(pc)) : null, about: 'Assets, name, context limit, checks and skills')),
                  ],
                ])
              else ...[
                Press('Pictures and sounds', here ? () => _go(context, Gallery(pc)) : null, about: 'All that this conversation has'),
                if (project) ...[
                  const SizedBox(height: 6),
                  Press('Project settings', here ? () => _go(context, ProjectSettings(pc)) : null, about: 'Assets, name, context limit, checks and skills'),
                ],
                const SizedBox(height: 6),
                Row(children: [Expanded(child: version), settings]),
              ],
            ]);
          }),
        ),
      );
    },
  );

  void _go(BuildContext context, Widget page) {
    final to = Navigator.of(context);
    leave();
    to.push(MaterialPageRoute<void>(builder: (_) => page));
  }

  Future<void> _do(BuildContext context, Future<dynamic> Function() what) async {
    if (await attempt(context, what)) leave();
  }

  Widget _lists(BuildContext context, Skin s) {
    final t = pc.tab, session = t['session'];
    final parked = t.list('parked'), saved = t.list('saved');
    return CustomScrollView(slivers: [
      if (parked.isNotEmpty) ...[
        SliverToBoxAdapter(child: Text('AT WORK', style: s.small.copyWith(color: s.accent))),
        SliverList.builder(
          itemCount: parked.length,
          itemBuilder: (context, n) {
            final p = parked[n];
            return _row(context, s, '${p['title']}', p['asks'] == true ? 'Needs you' : '${p['doing']}',
                () => _do(context, () => pc.ask('unpark', {'at': p['at']})),
                small: true, color: p['asks'] == true ? s.warn : null);
          },
        ),
      ],
      // Not on an older PC, and not where the list is hidden there.
      if (t['work_list'] == true) SliverToBoxAdapter(child: Working(pc)),
      if (t['todos'] != null) SliverToBoxAdapter(child: Todos(pc, leave: leave)),
      SliverToBoxAdapter(
        child: _head(s, 'CHATS', !pc.chatsShut.value, () => pc.shutChats(!pc.chatsShut.value), color: s.accent),
      ),
      if (!pc.chatsShut.value) SliverList.builder(
        itemCount: saved.length,
        itemBuilder: (context, n) {
          final c = saved[n];
          final here = c['id'] == session, elsewhere = c['elsewhere'] == true;
          return _row(context, s, '${c['title']}', ago(c['changed'] as int),
              here ? leave : elsewhere ? () => tell(context, 'It is open in another window on the PC')
                  : () => _do(context, () => pc.ask('resume', {'id': c['id']})),
              on: here, color: elsewhere ? s.dim : null);
        },
      ),
    ]);
  }

  Widget _row(BuildContext context, Skin s, String title, String right, VoidCallback go, {bool on = false, bool small = false, Color? color}) =>
      Material(
        color: on ? s['marked'] : Colors.transparent,
        shape: s.box(null),
        clipBehavior: Clip.antiAlias,
        child: InkWell(
          onTap: go,
          child: Padding(
            padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 9),
            child: Row(children: [
              Expanded(
                child: Text(title, maxLines: 1, overflow: TextOverflow.ellipsis,
                    style: s.body.copyWith(fontSize: 14, color: on ? s['chosen'] : color)),
              ),
              const SizedBox(width: 6),
              ConstrainedBox(
                constraints: BoxConstraints(maxWidth: small ? 110 : 60),
                child: Text(right, style: s.small.copyWith(color: on ? s['chosen'] : color), maxLines: 1, overflow: TextOverflow.ellipsis),
              ),
            ]),
          ),
        ),
      );
}

/// As the button with the two arrows at the top of the app on the PC.
class LookForUpdates extends StatelessWidget {
  const LookForUpdates(this.updates, {super.key});
  final Updates updates;

  Future<void> _look(BuildContext context) async {
    final came = await updates.lookAndGet();
    if (came != null && context.mounted) tell(context, came);
  }

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: Listenable.merge([updates.busy, updates.found]),
    builder: (context, _) => updates.busy.value
        ? const Padding(padding: EdgeInsets.all(17), child: Busy())
        : IconButton(
            tooltip: 'Check for updates',
            icon: Icon(Icons.sync, color: updates.found.value == null ? context.skin.dim : context.skin.good),
            onPressed: () => _look(context),
          ),
  );
}

/// A title that a tap opens and closes.
Widget _head(Skin s, String text, bool open, VoidCallback tap, {Color? color, Widget? after}) => InkWell(
  onTap: tap,
  child: ConstrainedBox(
    // High enough for a finger.
    constraints: const BoxConstraints(minHeight: 48),
    child: Row(children: [
      Icon(open ? Icons.arrow_drop_down : Icons.arrow_right, size: 20, color: s.dim),
      Expanded(child: Text(text, style: s.body.copyWith(fontSize: 14, color: color), maxLines: 2, overflow: TextOverflow.ellipsis)),
      ?after,
    ]),
  ),
);

/// What the project has open. "Do", "Tidy" and "Qidy" send it to Claude once it is idle.
class Todos extends StatefulWidget {
  const Todos(this.pc, {super.key, required this.leave});
  final Pc pc;
  final VoidCallback leave;

  static final _open = <String>{};
  static final _shutSections = <String>{};
  static bool _shut = false;

  @override
  State<Todos> createState() => _TodosState();
}

class _TodosState extends State<Todos> {
  Pc get pc => widget.pc;

  Future<void> _send(Json more) async {
    if (await attempt(context, () => pc.ask('todo', more)) && mounted) {
      tell(context, 'It waits above the message field until Claude is idle');
    }
  }

  Widget _buttons(Json more, {bool waits = false}) => waits
      ? Text('Queued', style: context.skin.small)
      : Row(mainAxisSize: MainAxisSize.min, children: [
          Press('Qidy', () => _send({...more, 'tidy': true, 'quick': true}),
              small: true,
              about: 'Quick Tidy: asks you nothing, takes what Claude recommends, also to remove or rewrite'),
          const SizedBox(width: 4),
          Press('Tidy', () => _send({...more, 'tidy': true}), small: true, about: 'Only brings it up to date'),
          const SizedBox(width: 4),
          Press('Do', () => _send({...more, 'tidy': false}), small: true, about: 'Claude does it'),
        ]);

  static const _sections = [('fresh', 'Fresh TODOs'), ('expired', 'Expired TODOs'), ('old', 'Old TODOs')];

  /// Fresh, Expired or Old TODOs, as the sections of the PC, each with its categories.
  List<Widget> _section(Skin s, List<Json> groups, String age, String name) {
    final of = <Json>[
      for (final g in groups)
        {'name': g['name'], 'items': [for (final i in (g['items'] as List).cast<Json>()) if (i['age'] == age) i]},
    ]..removeWhere((g) => (g['items'] as List).isEmpty);
    final count = of.fold(0, (n, g) => n + (g['items'] as List).length);
    final shown = !Todos._shutSections.contains(age);
    return [
      _head(s, '$name  ·  $count', shown, () {
        setState(() => shown ? Todos._shutSections.add(age) : Todos._shutSections.remove(age));
      }, color: age == 'expired' && count > 0 ? s.warn : s.accent),
      if (shown) ..._groups(s, of, age),
    ];
  }

  /// `age`: the section these stand in, if the list is sorted.
  List<Widget> _groups(Skin s, List<Json> groups, String? age) {
    String id(Json g) => age == null ? '${g['name']}' : '$age/${g['name']}';
    bool open(Json g) => Todos._open.contains(id(g));
    Json of(Json g) => {'group': g['name'], 'age': ?age};
    return [
        for (final g in groups) ...[
          _head(s, '${g['name']} (${(g['items'] as List).length})', open(g), () {
            setState(() => open(g) ? Todos._open.remove(id(g)) : Todos._open.add(id(g)));
          }, after: open(g) && (g['items'] as List).length > 1 ? _buttons(of(g)) : null),
          if (open(g))
            for (final i in (g['items'] as List).cast<Json>())
              Padding(
                padding: const EdgeInsets.fromLTRB(20, 3, 0, 3),
                child: Row(children: [
                  Expanded(
                    child: GestureDetector(
                      onTap: () => showDialog<void>(
                        context: context,
                        builder: (context) => AlertDialog(
                          title: Text('${i['title']}', style: s.head.copyWith(fontSize: s.size + 1)),
                          content: SingleChildScrollView(
                            child: SelectableText('${i['whole']}\n\n${i['file']}:${i['line']}', style: s.body),
                          ),
                        ),
                      ),
                      child: Text('${i['title']}', style: s.body.copyWith(fontSize: 13.5), maxLines: 4, overflow: TextOverflow.ellipsis),
                    ),
                  ),
                  const SizedBox(width: 6),
                  _buttons({...of(g), 'title': i['title'], 'line': i['line']}, waits: i['waits'] == true),
                ]),
              ),
        ],
    ];
  }

  @override
  Widget build(BuildContext context) {
    final s = context.skin, t = pc.tab;
    final groups = t.list('todos'), made = t['todos_made'] == true, works = t['todos_works'] == true;
    final all = groups.fold(0, (n, g) => n + (g['items'] as List).length);
    return Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
      _head(s, made ? 'TODO  ·  $all' : 'TODO', !Todos._shut, () => setState(() => Todos._shut = !Todos._shut), color: s.accent),
      if (!Todos._shut) ...[
        if (t['todos_sorted'] != true)
          ..._groups(s, groups, null)
        else
          for (final (age, name) in _sections) ..._section(s, groups, age, name),
        if (made && all == 0 && !works) Text('Nothing is open', style: s.small),
        const SizedBox(height: 4),
        if (works)
          Row(children: [const Busy(size: 12), const SizedBox(width: 8), Text('Haiku writes the list', style: s.small)])
        else
          Wrap(spacing: 6, runSpacing: 4, children: [
            if (made) ...[
              Press('Update', () => attempt(context, () => pc.ask('todo_make', {'over': false})), small: true,
                  about: t['todos_changed'] == true ? 'The files have changed since. Haiku reads only the changes' : 'The files have not changed since'),
              Press('Start over', () => attempt(context, () => pc.ask('todo_make', {'over': true})), small: true,
                  about: 'Haiku makes the list again from all files. Costs about 1 to 6 cents at API prices'),
            ] else
              Press('Make the list', () => attempt(context, () => pc.ask('todo_make', {'over': true})), small: true,
                  about: 'Haiku looks for the open work of this project. Costs about 1 to 6 cents at API prices'),
          ]),
      ],
    ]);
  }
}

/// The notes of new features, as above the Live Queue on the PC, until dismissed here.
class News extends StatelessWidget {
  const News(this.pc, {super.key});
  final Pc pc;

  @override
  Widget build(BuildContext context) {
    final s = context.skin;
    final all = pc.hub.list('news').where((n) => (n['number'] as int) > pc.newsSeen.value).toList();
    return Container(
      margin: const EdgeInsets.only(top: 6),
      padding: const EdgeInsets.fromLTRB(8, 4, 8, 6),
      decoration: s.boxed(s.card, s.line),
      constraints: const BoxConstraints(maxHeight: 180),
      child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.stretch, children: [
        Row(children: [
          Expanded(child: Text("What's new", style: s.body.copyWith(color: s.accent))),
          Press('Dismiss', () => pc.dismissNews(all.first['number'] as int), small: true),
        ]),
        Flexible(
          child: ListView(shrinkWrap: true, padding: EdgeInsets.zero, children: [
            for (final n in all) ...[
              Text('${n['title']}', style: s.body.copyWith(fontSize: 13.5, fontWeight: FontWeight.w600)),
              Text('${n['text']}', style: s.small),
              const SizedBox(height: 6),
            ],
          ]),
        ),
      ]),
    );
  }
}

/// Which projects test or build on the PC, and which wait for it.
class Queue extends StatefulWidget {
  const Queue(this.pc, {super.key, this.most = 170});
  final Pc pc;
  final double most;

  @override
  State<Queue> createState() => _QueueState();
}

class _QueueState extends State<Queue> {
  late final Timer _timer;

  @override
  void initState() {
    super.initState();
    _timer = Timer.periodic(const Duration(seconds: 1), (_) => setState(() {}));
  }

  @override
  void dispose() {
    _timer.cancel();
    super.dispose();
  }

  /// About how long, in words.
  static String _about(int s) => s < 60 ? '<1 min' : s < 3600 ? '${(s / 60).round()} min' : '${s ~/ 3600}h ${s ~/ 60 % 60}m';

  @override
  Widget build(BuildContext context) {
    final s = context.skin;
    final queue = widget.pc.tab['queue'] as Json? ?? const {};
    final works = (queue['at_work'] as List? ?? const []).cast<Json>(), waits = (queue['waiting'] as List? ?? const []).cast<Json>();
    final now = DateTime.now().millisecondsSinceEpoch ~/ 1000;
    final at = waits.indexWhere((r) => r['here'] == true);
    final mine = at >= 0
        ? (waits[at]['next'] == true ? ' · next' : ' · place ${at + 1}')
        : works.any((r) => r['here'] == true) ? ' · at work' : '';
    Widget row(Json r, String mark, Color color, String time) => Padding(
      padding: const EdgeInsets.symmetric(vertical: 2),
      child: Row(children: [
        SizedBox(width: 20, child: Text(mark, style: s.small.copyWith(color: color))),
        Expanded(
          child: Text('${r['name']}  ${r['what'] ?? ''}', maxLines: 1, overflow: TextOverflow.ellipsis,
              style: s.small.copyWith(color: r['here'] == true ? s.accent : s.text)),
        ),
        Text(time, style: s.small.copyWith(color: color)),
      ]),
    );
    return ConstrainedBox(
      constraints: BoxConstraints(maxHeight: widget.most),
      child: SingleChildScrollView(
        child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
          Divider(height: 10, color: s.line),
          Text('Live Queue$mine', style: s.small.copyWith(color: s.accent, fontWeight: FontWeight.w700)),
          for (final r in works) row(r, '▶', s.good, r['since'] == null ? '' : clock((now - (r['since'] as int)).clamp(0, 1 << 30))),
          for (final (n, r) in waits.indexed)
            row(r, '${n + 1}.', s.dim, r['next'] == true ? 'now' : '${_about(r['left'] as int? ?? 0)}${r['more'] == true ? '+' : ''}'),
        ]),
      ),
    );
  }
}

/// Every command of Claude, by a tap.
class Commands extends StatelessWidget {
  const Commands(this.pc, {super.key, required this.leave});
  final Pc pc;
  final VoidCallback leave;

  Future<void> _tap(BuildContext context, Json e) async {
    final name = '/${e['name']}';
    final choices = (e['choices'] as List? ?? const []).cast<List<dynamic>>();
    if (choices.isNotEmpty) {
      final value = await choose<String>(context, name, [
        for (final c in choices) ('${c[1]}', '${c[0]}', '${c[2]}'),
        ('\u0000', 'Type it…', ''),
      ], null);
      if (value == null || !context.mounted) return;
      if (value == '\u0000') return _fill('$name ');
      final what = switch (e['name']) {
        'model' => ('model', {'value': value}),
        'effort' when value != 'auto' => ('effort', {'value': value}),
        _ => ('say', {'text': '$name $value'}),
      };
      if (await attempt(context, () => pc.ask(what.$1, what.$2))) leave();
      return;
    }
    if (e['run'] != true) return _fill('$name ');
    if (await attempt(context, () => pc.ask('say', {'text': name}))) leave();
  }

  void _fill(String text) {
    pc.draft.set(text);
    leave();
  }

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: pc.tab,
    builder: (context, _) {
      final s = context.skin, groups = pc.tab.list('commands');
      return SafeArea(
        child: ListView(padding: const EdgeInsets.all(10), children: [
          Text('Commands', style: s.head),
          const FadingLine(),
          if (groups.isEmpty) Text('Claude tells its commands once it runs here.', style: s.body.copyWith(color: s.dim)),
          for (final g in groups) ...[
            Padding(
              padding: const EdgeInsets.only(top: 10, bottom: 4),
              child: Text('${g['title']}', style: s.small.copyWith(color: s.accent)),
            ),
            for (final e in (g['all'] as List).cast<Json>())
              InkWell(
                onTap: () => _tap(context, e),
                child: Padding(
                  padding: const EdgeInsets.symmetric(vertical: 7, horizontal: 4),
                  child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
                    Text('/${e['name']}', style: s.body),
                    if ('${e['about'] ?? ''}'.isNotEmpty) Text('${e['about']}', style: s.small, maxLines: 2, overflow: TextOverflow.ellipsis),
                  ]),
                ),
              ),
          ],
        ]),
      );
    },
  );
}
