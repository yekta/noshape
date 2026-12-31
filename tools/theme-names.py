#!/usr/bin/env python3
"""Rebases a branch written before 31 Dec 2026 over the end of the old colour table (`theme::p()`, `theme::light()`).

In the branch's worktree, with everything committed, instead of `git rebase origin/main`:

    git fetch -q origin && git show origin/main:tools/theme-names.py | python3 -

It writes the branch's own commits again with the new names (`theme::p().text` is `noshape_ui::role::text_primary()`),
only in the files the branch changes, then rebases them on origin/main. Without the first step every line renamed on
main clashes with the branch's. A clash that is left is an ordinary one: solve it and `git rebase --continue`. Check
afterwards that the crates compile. On a branch without old names it is a plain rebase. `--onto <commit>` rebases on
something else than origin/main.
"""
import os
import re
import subprocess
import sys
import tempfile

NEW = {
    'text': 'text_primary', 'text_muted': 'text_secondary', 'accent': 'accent_fill', 'border': 'border_subtle',
    'panel': 'surface_panel', 'text_invalid': 'danger_text', 'border_strong': 'border_control',
    'error_fill': 'danger_soft', 'focus': 'border_focus', 'warn_fill': 'warning_soft', 'accept': 'success_fill',
    'success': 'success_fill', 'field_outline': 'border_control', 'menu_outline': 'menu_edge',
    'cancel': 'danger_fill', 'modal_bg': 'surface_panel', 'rail': 'surface_stripe', 'panel_hover': 'state_hover',
    'row_hover': 'row_hover', 'dialog_bg': 'form_fill', 'text_faint': 'text_faint', 'accent_soft': 'state_selected',
    'error': 'form_error', 'emphasis': 'text_emphasis', 'info': 'info_fill', 'info_fill': 'info_soft',
    'info_outline': 'info_outline', 'info_text': 'info_text', 'panel_active': 'state_pressed',
    'panel_raised': 'surface_raised', 'app_bg': 'surface_app', 'warn_outline': 'warning_outline',
    'error_outline': 'danger_outline', 'row_related': 'state_related', 'warning': 'warning_fill',
    'tooltip': 'surface_tooltip', 'link': 'text_link', 'modal_backdrop': 'surface_backdrop',
    'icon_tertiary': 'icon_faint', 'table_header': 'surface_table_head',
    'table_header_focus': 'surface_table_head_on', 'bg_senary': 'surface_cell', 'query_active': 'surface_query',
    'rollback': 'rollback_line', 'illustration': 'icon_art', 'panel_inactive': 'surface_title_bar',
    'tab_inactive': 'surface_tab', 'strip_inactive': 'surface_tab', 'tab_bar': 'surface_tab_bar',
    'search_fill': 'surface_search', 'overlay_shadow': 'surface_shade', 'text_rolled_back': 'text_rolled_back',
    'button_disabled': 'action_disabled', 'button_disabled_text': 'action_disabled_text',
    'accent_hover': 'action_hover',
}
OLD = '|'.join(sorted(NEW, key=len, reverse=True))
START = r'(?:(?<=\.\.)|(?<![\w.:]))'
THEME = r'(?:(?:crate|noshape_app_core)::)?'
OWN = ('crates/theme/', 'crates/scene/', 'crates/render/', 'crates/app-core/src/theme.rs')


def renamed(s, roles):
    if not re.search(r'\bp\(\)|\bpal\b|\bbridge\b|theme::(?:light|p)\b|p\};', s):
        return s
    role = lambda m: f'noshape_ui::role::{NEW[m[1]]}()'

    def line(s):
        s = re.sub(START + THEME + r'theme::light\(\)\.(%s)\b(?!\()' % OLD, lambda m: f'gpui_kit::with_light_colors({role(m)[:-2]})', s)
        s = re.sub(START + THEME + r'(?:theme::)?p\(\)\.(%s)\b(?!\()' % OLD, role, s)
        s = re.sub(START + r'pal\.(%s)\b(?!\()' % OLD, role, s)
        return re.sub(r'\bt(\(\))?\.bridge\.(%s)\b' % OLD, lambda m: f't{m[1] or ""}.{roles[NEW[m[2]]]}', s)

    s = '\n'.join(line(l) if 'p().' in l or 'light().' in l or 'pal.' in l or '.bridge.' in l else l for l in s.split('\n'))
    if 'pal.' not in s or not re.search(START + r'pal\.', s):
        let = r'let pal = (?:' + THEME + r'theme::)?(?:p|light)\(\);'
        s = re.sub(r'(?m)^[ \t]*' + let + r'[ \t]*\n', '', s)
        s = re.sub(let + r'[ \t]*', '', s)
        s = re.sub(r'(?m)^[ \t]*let _ = pal;\n', '', s)
        s = s.replace('let (pal, new) = (p(), noshape_ui::floating());', 'let new = noshape_ui::floating();')
    if 'p()' not in s or not re.search(START + r'p\(\)', s):
        s = re.sub(r'(?m)^[ \t]*use crate::theme::p;\n', '', s)
        s = re.sub(r'use crate::theme::\{p, (with_alpha(?: as theme_with_alpha)?)\};', r'use crate::theme::\1;', s)
        s = s.replace('use crate::theme::{Look, Shade, p};', 'use crate::theme::{Look, Shade};')
    return s


def git(*args, data=None, env=None):
    r = subprocess.run(('git',) + args, input=data, capture_output=True, env={**os.environ, **(env or {})})
    if r.returncode:
        sys.exit(f'git {args[0]}: {r.stderr.decode().strip()}')
    return r.stdout


def text(*args, **kw):
    return git(*args, **kw).decode().strip()


def main():
    onto = sys.argv[sys.argv.index('--onto') + 1] if '--onto' in sys.argv else 'origin/main'
    os.chdir(text('rev-parse', '--show-toplevel'))
    if text('status', '--porcelain', '--untracked-files=no'):
        sys.exit('Commit your changes first.')
    if any(os.path.exists(text('rev-parse', '--git-path', d)) for d in ('rebase-merge', 'rebase-apply')):
        sys.exit('A rebase is still under way here.')
    role_file = git('show', f'{onto}:crates/ui/src/role.rs').decode()
    roles = dict(re.findall(r'^    (\w+) = ([\w.]+);', role_file, re.M))
    if 'state_hover' not in roles:
        sys.exit(f'{onto} still has the old names: nothing to do yet.')
    before = text('rev-parse', 'HEAD')
    base = text('merge-base', 'HEAD', onto)
    if text('rev-list', '--merges', f'{base}..HEAD'):
        sys.exit('The branch holds a merge commit: rebase it by hand first.')
    commits = text('rev-list', '--reverse', '--topo-order', f'{base}..HEAD').split()
    files = text('-c', 'core.quotepath=off', 'diff', '--no-renames', '--name-only', base, 'HEAD').split('\n')
    files += text('-c', 'core.quotepath=off', 'log', '--no-renames', '--name-only', '--format=', f'{base}..HEAD').split('\n')
    files = sorted({f for f in files if f.startswith('crates/') and f.endswith('.rs') and not f.startswith(OWN)})
    blobs = {}

    def blob(sha):
        if not sha.strip('0'):
            return sha
        if sha not in blobs:
            old = git('cat-file', 'blob', sha).decode()
            new = renamed(old, roles)
            blobs[sha] = sha if new == old else text('hash-object', '-w', '--stdin', data=new.encode())
        return blobs[sha]

    env = {'GIT_INDEX_FILE': os.path.join(tempfile.mkdtemp(prefix='theme-names-'), 'index')}

    def tree(rows):
        """The tree after these files changed too, with the new names in the branch's own."""
        info = ''.join(f'{mode} {blob(sha) if path in files else sha}\t{path}\n' for mode, sha, path in rows)
        git('update-index', '--index-info', data=info.encode(), env=env)
        return text('write-tree', env=env)

    def changed(commit):
        raw = git('diff-tree', '-r', '-z', '--raw', '--no-renames', '--no-commit-id', commit).decode().split('\0')
        return [(m.split()[1], m.split()[3], path) for m, path in zip(raw[::2], raw[1::2])]

    git('read-tree', base, env=env)
    held = git('ls-tree', '-z', base, '--', *files).decode().split('\0') if files else []
    rows = [(row.split()[0], row.split()[2], row.split('\t', 1)[1]) for row in held if row]
    start = tip = text('commit-tree', tree(rows), '-p', base, '-m', 'the new names, thrown away')
    for c in commits:
        an, ae, ad, cn, ce = text('show', '-s', '--format=%an%n%ae%n%aI%n%cn%n%ce', c).split('\n')
        names = {'GIT_AUTHOR_NAME': an, 'GIT_AUTHOR_EMAIL': ae, 'GIT_AUTHOR_DATE': ad,
                 'GIT_COMMITTER_NAME': cn, 'GIT_COMMITTER_EMAIL': ce}
        tip = text('commit-tree', tree(changed(c)), '-p', tip, '-F', '-', data=git('show', '-s', '--format=%B', c), env=names)
    os.remove(env['GIT_INDEX_FILE'])
    os.rmdir(os.path.dirname(env['GIT_INDEX_FILE']))
    who = {k: v for k, v in names.items() if 'COMMITTER' in k} if commits else {}
    git('update-ref', f'refs/theme-names/{before[:10]}', before)
    print(f'{len(commits)} commits, {len(files)} files. To undo all of it: git reset --hard {before[:10]}', flush=True)
    git('reset', '--hard', tip)
    r = subprocess.run(['git', 'rebase', '--onto', onto, start], env={**os.environ, **who, 'GIT_EDITOR': 'true'})
    after = text('rev-list', '--reverse', '--topo-order', f'{onto}..HEAD').split()
    if r.returncode == 0 and len(after) == len(commits):
        for row in text('for-each-ref', '--format=%(objectname) %(refname:short)', 'refs/heads').split('\n'):
            sha, name = row.split(' ', 1)
            if sha in commits[:-1]:
                print(f'{name} is still on the old commit {sha[:10]}; the same commit is now {after[commits.index(sha)][:10]}')
    left = subprocess.run(['git', 'grep', '-nE', r'theme::p\(\)|theme::light\(\)|theme::Palette|\blet pal\b|\bpal\.|\.bridge\.', '--', *files],
                          capture_output=True, text=True).stdout if files else ''
    if left:
        print('Old names left to change by hand:\n' + left)
    sys.exit(r.returncode)


if __name__ == '__main__':
    main()
