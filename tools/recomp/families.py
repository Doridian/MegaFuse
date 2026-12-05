"""Which routines each call through a register or a table can reach
(tools/recomp).

The traces say where each indirect `jsr`/`jmp` went (calls.VERSION.txt,
mdtrace --edges).  Sites that share a target form a family; its members
share one signature (dataflow.py), so a call through the family's
pointer can reach any of them.  Members no trace reached join a family
from the code:

- a table the code calls through (`movea.l (tbl,pc,dn),an; jsr (an)`,
  `jmp (tbl,pc,dn)`): its entries, with its site's family;
- a routine in a table of pointers: the family of its traced neighbours
  in the table (an area record's handlers);
- any other routine whose address the code stores (`move.l #f,...`)
  goes with the family most traced routines stored the same way belong
  to: pushed as an argument to func_001222, func_00053E or func_0003E8
  (a task's routine), written to (0x2,an) or 0xFF80D0 (an object's), to
  0xFF80E0 (the scene)...; stored at an address no traced routine is
  but next to one (within 0x20: a slot of the same table), with that
  one's family.

What is left over (no trace, no telling store) forms one family of its
own.

For each member, the sites known to call it (`reach`): those the traces
saw call it or whose table holds it; for one that joined by its table
of pointers or by a store, the sites of the traced routines it joined
by (its neighbours, those stored the same way).  None known (left over,
the step's): its family's.
"""
import bisect
import collections
import os

TOP = os.path.dirname(os.path.dirname(os.path.dirname(
    os.path.abspath(__file__))))


def load_calls(version):
    path = os.path.join(TOP, 'calls.%s.txt' % version)
    out = []
    if os.path.exists(path):
        for line in open(path):
            t = line.split('#')[0].split()
            if t:
                out.append((int(t[0], 16), int(t[1], 16)))
    return out


def store_patterns(d, ks, t):
    """How the code stores the address t: 'arg F' (pushed, then a call
    to F), or 'mnemonic dest-kind where'."""
    pats = set()
    for a, i in d.insns.items():
        for o in i.ops:
            if o.kind == 'imm' and o.size == 'l' and o.val == t:
                dst = i.ops[-1]
                if dst.kind == 'predec' and dst.reg == 7:
                    j = bisect.bisect_left(ks, a)
                    for k in ks[j + 1:j + 5]:
                        n = d.insns[k]
                        if n.mn == 'jsr' and n.target is not None:
                            pats.add('arg %X' % n.target)
                            break
                elif dst.kind == 'disp':
                    pats.add('%s (%d,an)' % (i.mn, dst.val))
                elif dst.kind in ('absw', 'absl'):
                    pats.add('%s %X' % (i.mn, dst.addr))
    return pats


def families(d, routines, version, taken, step=(), reach=None):
    """[(sites, members)]: taken, the routines whose address the code or
    a pointer names (they may be called through a pointer); step, the
    reset routine and the main loop's (Game::boot, Game::step: the
    registers go from one to the next in a Regs), a family of their
    own.  reach, a dict: filled with each member's known sites (a member
    with none known isn't in it)."""
    if reach is None:
        reach = {}
    step = set(e for e in step if e in routines)
    taken = set(taken) - step
    ks = sorted(d.insns)
    calls = [(s, t) for s, t in load_calls(version) if t in routines]
    parent = {}

    def find(x):
        while parent.setdefault(x, x) != x:
            parent[x] = parent[parent[x]]
            x = parent[x]
        return x
    sites = set(s for s, _ in calls)
    # the tables the code calls through: their entries
    table_of = {}
    for a, i in d.insns.items():
        if i.mn in ('jsr', 'jmp') and i.ops[0].kind == 'pcindex':
            sites.add(a)
            table_of[a] = jump_table(d, i.ops[0].addr, routines)
        elif i.mn in ('jsr', 'jmp') and i.ops[0].kind in ('ind', 'index',
                                                          'disp'):
            sites.add(a)
    for s in sites:
        find(s)
    by_target = collections.defaultdict(set)
    for s, t in calls:
        by_target[t].add(s)
    for s, ts in table_of.items():
        for t in ts:
            by_target[t].add(s)
    for t, ss in by_target.items():
        ss = sorted(ss)
        for s in ss[1:]:
            parent[find(s)] = find(ss[0])
    members = collections.defaultdict(set)
    for t, ss in by_target.items():
        members[find(next(iter(ss)))].add(t)
        reach[t] = set(ss)
    # the rest of what is taken, by how it is stored
    vote = collections.defaultdict(collections.Counter)
    # the sites of the routines stored that way, by family
    voters = collections.defaultdict(lambda: collections.defaultdict(set))
    for root, ms in members.items():
        for t in ms:
            for p in store_patterns(d, ks, t):
                vote[p][root] += 1
                voters[p][root] |= by_target[t]
    known = set().union(*members.values()) if members else set()
    # a routine in a table of pointers goes with the family its traced
    # neighbours in the table belong to (an area record's handlers,
    # D_00A0D0, are called through 0x9E80 one by one)
    fam_of = {}
    for root, ms in members.items():
        for m in ms:
            fam_of[m] = root
    runs = []
    for a in sorted(d.ptrs):
        if runs and a == runs[-1][-1] + 4:
            runs[-1].append(a)
        else:
            runs.append([a])
    for run in runs:
        targets = [d.ptrs[a] for a in run]
        roots = collections.Counter(fam_of[t] for t in targets if t in fam_of)
        if not roots:
            continue
        root = roots.most_common(1)[0][0]
        near_sites = set().union(*(by_target[t] for t in targets
                                   if fam_of.get(t) == root))
        for t in targets:
            if t in routines and t not in known:
                members[root].add(t)
                known.add(t)
                reach[t] = set(near_sites)
    # absolute stores by address, for the neighbours' vote below
    near = collections.defaultdict(collections.Counter)
    near_voters = collections.defaultdict(
        lambda: collections.defaultdict(set))
    for p, c in vote.items():
        f = p.split()
        if len(f) == 2 and f[0] != 'arg' and not f[1].startswith('('):
            near[(f[0], int(f[1], 16))].update(c)
            for root, ss in voters[p].items():
                near_voters[(f[0], int(f[1], 16))][root] |= ss
    left = set()
    for t in sorted(taken - known):
        best = collections.Counter()
        by = collections.defaultdict(set)
        pats = store_patterns(d, ks, t)
        for p in pats:
            best.update(vote.get(p, {}))
            for root, ss in voters.get(p, {}).items():
                by[root] |= ss
        if not best:
            # stored where no traced routine is, but next to where some
            # are: a slot of the same table of pointers (func_0054AE at
            # 0xA9AA, between func_0093B8's and func_00C886's)
            for p in pats:
                f = p.split()
                if len(f) == 2 and f[0] != 'arg' and not f[1].startswith('('):
                    a = int(f[1], 16)
                    for (mn, b), c in near.items():
                        if mn == f[0] and b != a and abs(b - a) <= 0x20:
                            best.update(c)
                            for root, ss in near_voters[(mn, b)].items():
                                by[root] |= ss
        if best:
            root = best.most_common(1)[0][0]
            members[root].add(t)
            if by[root]:
                reach[t] = set(by[root])
        else:
            left.add(t)
    out = []
    groups = collections.defaultdict(set)
    for s in sites:
        groups[find(s)].add(s)
    for root, ss in groups.items():
        out.append((ss, members.get(root, set())))
    if left:
        out.append((set(), left))
    if step:
        out.append((set(), step))
    return out


def jump_table(d, base, routines):
    """The routines a table at base calls or jumps to: longs (a call
    table) or 4-byte entries of code (a jump table, its entries are
    routines themselves)."""
    out = set()
    if base in d.jtbl:
        a = base
        while a in d.jtbl_entries:
            if a in routines:
                out.add(a)
            a += 4
        return out
    for a, v in d.call_table(base):
        if v in routines:
            out.add(v)
    return out
