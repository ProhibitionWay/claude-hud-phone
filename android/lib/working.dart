/// "Working on", as above the chat on the PC: the project's tasks, done or open. The PC has Haiku write the list, and only
/// while somebody looks: here, while it is open.
library;

import 'dart:async';

import 'package:material_ui/material_ui.dart';

import 'look.dart';
import 'pc.dart';

class Working extends StatefulWidget {
  const Working(this.pc, {super.key});
  final Pc pc;

  /// Folded at first: to open it uses the plan.
  static bool _open = false;

  @override
  State<Working> createState() => _WorkingState();
}

class _WorkingState extends State<Working> {
  late final Timer _every;
  Json? _list;
  int? _of;
  bool _asking = false;

  Pc get pc => widget.pc;

  @override
  void initState() {
    super.initState();
    _every = Timer.periodic(const Duration(seconds: 3), (_) => _look());
    _look();
  }

  @override
  void dispose() {
    _every.cancel();
    super.dispose();
  }

  Future<void> _look() async {
    final life = WidgetsBinding.instance.lifecycleState;
    if (!mounted || !Working._open || _asking || pc.reach.value != Reach.there) return;
    if (life != null && life != AppLifecycleState.resumed) return;
    _asking = true;
    final of = pc.key.value;
    try {
      final list = await pc.ask('work') as Json;
      if (mounted) {
        setState(() {
          _list = list;
          _of = of;
        });
      }
    } on Refused {
      // The next look asks again.
    } finally {
      _asking = false;
    }
  }

  @override
  Widget build(BuildContext context) {
    final s = context.skin;
    // Not the list of another project.
    final list = _of == pc.key.value ? _list : null;
    final tasks = (list?['tasks'] as List? ?? const []).cast<Json>();
    final steps = (list?['steps'] as List? ?? const []).cast<String>();
    return Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
      InkWell(
        onTap: () {
          setState(() => Working._open = !Working._open);
          _look();
        },
        child: ConstrainedBox(
          constraints: const BoxConstraints(minHeight: 48),
          child: Row(children: [
            Icon(Working._open ? Icons.arrow_drop_down : Icons.arrow_right, color: s.dim),
            Text('WORKING ON', style: s.small.copyWith(color: s.accent)),
          ]),
        ),
      ),
      if (Working._open) ...[
        if (list?['now'] == null) for (final step in steps) _step(s, step),
        // The newest on top, with Claude's last steps under the one it is at.
        for (var n = tasks.length - 1; n >= 0; n--) ...[
          Padding(
            padding: const EdgeInsets.symmetric(vertical: 3),
            child: Row(crossAxisAlignment: CrossAxisAlignment.start, children: [
              SizedBox(
                width: 22,
                child: Text(tasks[n]['done'] == true ? '✔' : list?['now'] == n ? '▶' : '•',
                    style: s.body.copyWith(color: list?['now'] == n ? s.accent : s.dim)),
              ),
              Expanded(child: Text('${tasks[n]['text']}', style: s.body.copyWith(fontSize: 13.5))),
            ]),
          ),
          if (list?['now'] == n) for (final step in steps) _step(s, step),
        ],
        if (tasks.isEmpty)
          Text(list == null || list['asking'] == true ? 'Reading the chat…' : 'No tasks yet', style: s.small),
      ],
    ]);
  }

  Widget _step(Skin s, String text) => Padding(
    padding: const EdgeInsets.only(left: 22),
    child: Text(text, style: s.small, maxLines: 1, overflow: TextOverflow.ellipsis),
  );
}
