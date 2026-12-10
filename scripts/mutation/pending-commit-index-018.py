"""Mutation list for the pending commit's index (spec 018, AC15):
`ProjectRepository::staged_index` reads the index git names in
`GIT_INDEX_FILE` when it lies directly in the repository's own git directory,
resolving a relative value from the work tree's root, and every reader of what
a commit stages reads it: `list_staged_specs`, behind `derive-dependencies
--staged` and `derive-references --staged`, and `check-artifact-size
--staged`'s project-file and part readers. M1 and M5 to M7 each put one reader
back on `.git/index`, which a `git commit -a` or a path-list commit through
the shipped hook then misses; M2 to M4 and M8 each change the rule that decides
whose index a value names; M9 to M11 each take the rule out of one primitive's
description; M12 reads `GIT_INDEX_FILE` at each read rather than once, at
startup (`CFG-ENV-001`).

The shipped hook's copy of a path-list commit's re-staged specs into the
shared `index.lock` lies outside `runtime/`, where `run.py` mutates nothing:
`runtime/tests/commit_kinds_hook.rs`'s path-list cases fail with the copy
removed or its project prefix dropped, and its missing-lock case fails with
the guard against writing an `index.lock` git never held removed.

Run with `python3 scripts/mutation/run.py scripts/mutation/pending-commit-index-018.py
[ID ...]`; see run.py for the format. This file is data, read with
ast.literal_eval: keep every value a literal. An id is never reused: a
mutation that no longer applies is removed, and the next one takes the next
free number. When the code a mutation anchors on changes, update the anchor
in the same change; `run.py --check` names every anchor that no longer
matches exactly once.
"""

EXPECTED_SURVIVORS = {}

MUTATIONS = [
    (
        'M1 staged_index never reads the file GIT_INDEX_FILE names',
        'src/primitives/mod.rs',
        'Some(file) => git2::Index::open(&file),',
        'Some(_) => self.repository.index(),',
        '--test commit_kinds_hook',
    ),
    (
        'M2 a relative index file is resolved from the working directory',
        'src/primitives/mod.rs',
        'self.repository.workdir()?.join(named)',
        'named.to_path_buf()',
        'primitives::tests::a_relative_index_file_is_read_from_the_work_tree_root',
    ),
    (
        'M3 an index file anywhere is read as the repository\'s',
        'src/primitives/mod.rs',
        '(dir == self.repository.path().canonicalize().ok()?).then_some(file)',
        'Some(file)',
        'primitives::tests::another_repositorys_index_file_is_not_read',
    ),
    (
        'M4 a linked worktree\'s index file is judged against the common git directory',
        'src/primitives/mod.rs',
        '(dir == self.repository.path().canonicalize().ok()?).then_some(file)',
        '(dir == self.repository.commondir().canonicalize().ok()?).then_some(file)',
        'primitives::tests::a_linked_worktree_reads_its_own_index_file',
    ),
    (
        'M5 the staged spec list diffs HEAD against the repository\'s index',
        'src/primitives/mod.rs',
        'repository.diff_tree_to_index(head_tree.as_ref(), Some(&index), Some(&mut opts))?',
        'repository.diff_tree_to_index(head_tree.as_ref(), None, Some(&mut opts))?',
        '--test commit_kinds_hook every_kind_of_commit_derives_and_labels',
    ),
    (
        'M6 the staged size check reads a project file from the repository\'s index',
        'src/primitives/check_artifact_size.rs',
        '.and_then(|project| project.staged_index().ok());',
        '.and_then(|project| project.repository.index().ok());',
        '--test commit_kinds_hook every_kind_of_commit_refuses_growth',
    ),
    (
        'M7 the staged size check reads the parts from the repository\'s index',
        'src/primitives/check_artifact_size.rs',
        'let Ok(index) = project.staged_index() else {',
        'let Ok(index) = project.repository.index() else {',
        '--test commit_kinds_hook every_kind_of_commit_refuses_growth',
    ),
    (
        'M8 no index file is the repository\'s own',
        'src/primitives/mod.rs',
        '(dir == self.repository.path().canonicalize().ok()?).then_some(file)',
        'None',
        'primitives::tests::an_index_file_in_the_git_directory_is_the_repositorys',
    ),
    (
        'M9 derive-dependencies\' description leaves out which index staged reads',
        'src/schema/descriptions.rs',
        " (the index `GIT_INDEX_FILE` names if it lies directly in the repository's own git directory, a relative one from the work tree's root, else the repository's; spec 018)",
        '',
        '--test mcp descriptions_hold_the_detail_specs_point_at',
    ),
    (
        'M10 derive-references\' description leaves out which index staged reads',
        'src/schema/descriptions.rs',
        " The specs it writes are those the pending commit's index holds: the file `GIT_INDEX_FILE` names, as git names it for a hook, when that file lies directly in the repository's own git directory, a relative value resolved from the work tree's root, and the repository's index otherwise (spec 018).",
        '',
        '--test mcp descriptions_hold_the_detail_specs_point_at',
    ),
    (
        'M11 check-artifact-size\'s description leaves out which index staged reads',
        'src/schema/descriptions.rs',
        "measure each file's copy in the pending commit's index, the file `GIT_INDEX_FILE` names, as git names it for a hook, when that file lies directly in the repository's own git directory, a relative value resolved from the work tree's root, and the repository's index otherwise (spec 018), against its HEAD copy,",
        "measure each file's index copy against its HEAD copy,",
        '--test mcp descriptions_hold_the_detail_specs_point_at',
    ),
    (
        'M12 GIT_INDEX_FILE is read at each read of the pending commit\'s index',
        'src/primitives/mod.rs',
        'match index_file_env().and_then(|named| self.own_index_file(Path::new(named))) {',
        'match std::env::var_os("GIT_INDEX_FILE").and_then(|named| self.own_index_file(Path::new(&named))) {',
        '--test index_file_env_startup',
    ),
]
