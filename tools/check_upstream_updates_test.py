"""Properties of the canonical fork upstream checker.

CANONICAL COPY (SanHsien/repo-fleet-ops, ``tools/canonical/``), shipped to every fork next to
``check_upstream_updates.py`` as ``tools/check_upstream_updates_test.py``. Standard library only,
so a fork needs no test framework: ``python -m unittest discover -s tools -p
"check_upstream_updates_test.py"``.

Every test name states what it guards against. They pin behaviour -- not the implementation -- so
a copy of the checker that passes them is safe to run unattended in a workflow.
"""

from __future__ import annotations

import contextlib
import importlib.util
import io
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

CHECKER = Path(__file__).resolve().with_name("check_upstream_updates.py")


def _load():
    spec = importlib.util.spec_from_file_location("fleet_upstream_check_under_test", CHECKER)
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


check = _load()


def completed(stdout: str = "", returncode: int = 0, stderr: str = ""):
    return subprocess.CompletedProcess([], returncode, stdout=stdout, stderr=stderr)


def fake_gh(prs=(), issues=(), titles=None, created=None):
    """Serve numbered corpora newest first, honouring the listing limit or PR cursor."""
    corpora = {"pr": sorted(prs, reverse=True), "issue": sorted(issues, reverse=True)}
    calls: list[list[str]] = []

    def run(args: list[str]):
        calls.append(args)
        is_pr_page = args[:2] == ["api", "graphql"]
        if is_pr_page:
            limit = int(next(arg.split("=", 1)[1] for arg in args if arg.startswith("count=")))
            offset = int(
                next((arg.split("=", 1)[1] for arg in args if arg.startswith("cursor=")), "0")
            )
            corpus = corpora["pr"]
        else:
            limit = int(args[args.index("--limit") + 1])
            offset = 0
            corpus = corpora[args[0]]
        rows = [
            {
                "number": n,
                "title": (titles or {}).get(n, f"item {n}"),
                **({"createdAt": created[n]} if created and n in created else {}),
            }
            for n in corpus[offset : offset + limit]
        ]
        if is_pr_page:
            more = offset + limit < len(corpus)
            connection = {
                "nodes": rows,
                "pageInfo": {
                    "hasNextPage": more,
                    "endCursor": str(offset + limit) if more else None,
                },
            }
            return completed(json.dumps({"data": {"repository": {"pullRequests": connection}}}))
        return completed(json.dumps(rows))

    run.calls = calls
    return run


def baseline_for(sha: str, **extra) -> dict:
    return {
        "repo": "r",
        "branch": "main",
        "reviewed_through": sha,
        "reviewed_date": "2026-01-01",
        **extra,
    }


def git(cwd: Path, *args: str, when: str | None = None) -> str:
    env = {
        **({"GIT_COMMITTER_DATE": when, "GIT_AUTHOR_DATE": when} if when else {}),
        "GIT_AUTHOR_NAME": "t",
        "GIT_AUTHOR_EMAIL": "t@example.invalid",
        "GIT_COMMITTER_NAME": "t",
        "GIT_COMMITTER_EMAIL": "t@example.invalid",
        "PATH": os.environ.get("PATH", ""),
        "SYSTEMROOT": os.environ.get("SYSTEMROOT", ""),
        "HOME": str(cwd),
    }
    done = subprocess.run(
        ["git", *args], cwd=cwd, env=env, capture_output=True, text=True, encoding="utf-8"
    )
    assert done.returncode == 0, done.stderr
    return done.stdout.strip()


def commit(repo: Path, name: str, message: str) -> str:
    (repo / name).write_text(message, encoding="utf-8")
    git(repo, "add", name)
    git(repo, "commit", "-q", "-m", message)
    return git(repo, "rev-parse", "HEAD")


class PatchedCase(unittest.TestCase):
    """Slug resolution and ``gh`` are stubbed; a test overrides ``self.gh`` as needed."""

    def setUp(self):
        self.addCleanup(mock.patch.stopall)
        mock.patch.object(check, "upstream_slug", lambda repo, repo_dir=None: "owner/name").start()
        self.set_gh(fake_gh())

    def set_gh(self, fn):
        mock.patch.object(check, "run_gh", fn).start()


class TicketTruncation(PatchedCase):
    def test_listing_grows_until_it_reaches_the_watermark(self):
        """Upstream moved 2300 numbers past a watermark a 100-item listing cannot see."""
        gh = fake_gh(prs=range(1, 2301))
        self.set_gh(gh)
        scan = check.collect_new_tickets({"repo": "r", "reviewed_pr_through": 1100}, "pr")
        self.assertTrue(scan.complete)
        self.assertEqual([i["number"] for i in scan.items], list(range(1101, 2301)))
        self.assertEqual(len(gh.calls), 12)

    def test_later_page_failure_does_not_pass_the_partial_listing(self):
        gh = fake_gh(prs=range(1, 201))
        self.set_gh(lambda args: completed("", 1, "HTTP 502") if "cursor=100" in args else gh(args))
        self.assertIsNone(check.collect_new_tickets({"repo": "r"}, "pr"))

    def pr_pages(self, *pages):
        """Serve explicit ``(number, second)`` pages; returns the list of calls made."""
        calls = []

        def run(args):
            if args[:2] != ["api", "graphql"]:
                return completed("[]")
            calls.append(args)
            index = int(
                next((arg.split("=", 1)[1] for arg in args if arg.startswith("cursor=")), "0")
            )
            more = index + 1 < len(pages)
            connection = {
                "nodes": [
                    {"number": n, "title": str(n), "createdAt": f"2026-12-23T12:22:{second:02}Z"}
                    for n, second in pages[index]
                ],
                "pageInfo": {"hasNextPage": more, "endCursor": str(index + 1) if more else None},
            }
            return completed(json.dumps({"data": {"repository": {"pullRequests": connection}}}))

        self.set_gh(run)
        return calls

    def test_pull_requests_opened_in_the_same_second_may_come_in_either_order(self):
        """affaan-m/ECC #4486 and #4487: a complete listing was reported as unreadable."""
        self.pr_pages([(9, 30), (7, 20), (8, 20), (6, 10)])
        scan = check.collect_new_tickets({"repo": "r", "reviewed_pr_through": 6}, "pr")
        self.assertTrue(scan.complete)
        self.assertEqual([i["number"] for i in scan.items], [7, 8, 9])

    def test_a_number_out_of_order_across_seconds_is_still_unreadable(self):
        for rows in ([(7, 30), (9, 20)], [(9, 20), (9, 20)]):
            with self.subTest(rows=rows):
                self.pr_pages(rows)
                self.assertIsNone(check.collect_new_tickets({"repo": "r"}, "pr"))

    def test_a_watermark_tied_with_the_page_end_reads_the_next_page(self):
        calls = self.pr_pages([(9, 30), (7, 20)], [(8, 20), (6, 10)], [(5, 5)])
        scan = check.collect_new_tickets({"repo": "r", "reviewed_pr_through": 7}, "pr")
        self.assertEqual([i["number"] for i in scan.items], [8, 9])
        self.assertTrue(scan.complete)
        self.assertEqual(len(calls), 2)

    def test_listing_that_hits_the_cap_is_reported_incomplete_never_clean(self):
        """The rea reproduction: ~2300 unreviewed numbers behind a 1000-item gh cap."""
        self.set_gh(fake_gh(prs=range(1, 2301)))
        scan = check.collect_new_tickets({"repo": "r", "reviewed_pr_through": 0}, "pr", cap=1000)
        self.assertFalse(scan.complete)
        self.assertEqual(len(scan.items), check.TICKET_LIMIT_CAP)
        text = "\n".join(check.render_ticket_section("PRs", 0, scan, "pr", "docs/DECISIONS.md"))
        self.assertIn("INCOMPLETE", text)
        self.assertIn("NOT a full list", text)

    def test_incomplete_scan_exits_2_even_under_strict(self):
        """An unfinished scan must not collapse into the 'review needed' exit code."""
        self.set_gh(fake_gh(prs=range(1, 2301)))
        scan = check.collect_new_tickets({"repo": "r", "reviewed_pr_through": 0}, "pr", cap=1000)
        findings = check.Findings(
            {"repo": "r"}, [], prs=scan, issues=check.TicketScan([], True, 100)
        )
        code, message = check.exit_code(findings, strict=True)
        self.assertEqual(code, 2)
        self.assertIn("cap", message)

    def test_default_cap_still_finds_a_watermark_near_the_top_of_a_huge_history(self):
        """3000 PRs, 50 unreviewed: reaching the watermark ends the scan (not INCOMPLETE)."""
        self.set_gh(fake_gh(prs=range(1, 3001)))
        scan = check.collect_new_tickets({"repo": "r", "reviewed_pr_through": 2950}, "pr")
        self.assertTrue(scan.complete)
        self.assertEqual(len(scan.items), 50)

    def test_prs_and_issues_are_listed_with_state_all(self):
        """An item opened and closed between two runs is still one this fork never triaged."""
        gh = fake_gh(prs=[1], issues=[1])
        self.set_gh(gh)
        for kind in ("pr", "issue"):
            check.collect_new_tickets({"repo": "r"}, kind)
        pr, issue = gh.calls
        self.assertEqual(pr[:2], ["api", "graphql"])
        self.assertNotIn("states:", next(arg for arg in pr if arg.startswith("query=")))
        self.assertEqual(issue[issue.index("--state") + 1], "all")

    def test_exhausted_listing_with_nothing_new_is_complete_and_empty(self):
        self.set_gh(fake_gh(prs=range(1, 30)))
        scan = check.collect_new_tickets({"repo": "r", "reviewed_pr_through": 29}, "pr")
        self.assertTrue(scan.complete)
        self.assertEqual(scan.items, [])

    def test_cap_is_configurable(self):
        self.set_gh(fake_gh(prs=range(1, 500)))
        scan = check.collect_new_tickets({"repo": "r"}, "pr", cap=200)
        self.assertFalse(scan.complete)
        self.assertEqual(scan.limit, 200)

    def test_capped_listing_that_ends_right_above_the_watermark_is_complete(self):
        """Newest-first and contiguous: once `#watermark+1` is listed nothing can be missing."""
        self.set_gh(fake_gh(prs=range(1, 301)))
        scan = check.collect_new_tickets({"repo": "r", "reviewed_pr_through": 200}, "pr", cap=100)
        self.assertTrue(scan.complete)
        self.assertEqual([i["number"] for i in scan.items], list(range(201, 301)))


class SharedNumbering(PatchedCase):
    """PRs and issues share one number sequence; an issue number cannot hide a PR."""

    def scans(self, prs, issues, cap, watermark=10):
        self.set_gh(fake_gh(prs=prs, issues=issues))
        baseline = {"repo": "r", "reviewed_pr_through": watermark}
        baseline["reviewed_issue_through"] = watermark
        pr_scan = check.collect_new_tickets(baseline, "pr", cap=cap)
        issue_scan = check.collect_new_tickets(baseline, "issue", cap=cap)
        check.close_shared_number_gaps(pr_scan, issue_scan)
        return pr_scan, issue_scan

    def test_capped_pr_listing_whose_gap_is_all_issue_numbers_is_complete(self):
        prs = [*range(1, 11), *range(101, 401)]
        pr_scan, issue_scan = self.scans(prs, range(11, 101), cap=300)
        self.assertTrue(pr_scan.complete)
        self.assertTrue(issue_scan.complete)
        self.assertEqual([i["number"] for i in pr_scan.items], list(range(101, 401)))

    def test_a_number_neither_listing_accounts_for_keeps_the_scan_incomplete(self):
        """A deleted or transferred number could be anything: fail closed, never assume."""
        prs = [*range(1, 11), *range(101, 401)]
        issues = [n for n in range(11, 101) if n != 50]
        pr_scan, _ = self.scans(prs, issues, cap=300)
        self.assertFalse(pr_scan.complete)

    def test_an_unchecked_other_kind_proves_nothing(self):
        self.set_gh(fake_gh(prs=[*range(1, 11), *range(101, 401)]))
        pr_scan = check.collect_new_tickets({"repo": "r", "reviewed_pr_through": 10}, "pr", cap=300)
        for other in (None, check.TicketScan([], True, 1, disabled=True)):
            check.close_shared_number_gaps(pr_scan, other)
            self.assertFalse(pr_scan.complete)

    def test_incomplete_report_names_the_unreached_numbers_and_bounds_the_count(self):
        """rea: 3000 PRs listed down to #9438, watermark #7097 -- say exactly what is unknown."""
        prs = [*range(1, 11), *range(101, 401)]
        issues = [n for n in range(11, 101) if n not in (50, 51)]
        pr_scan, _ = self.scans(prs, issues, cap=300)
        text = "\n".join(check.render_ticket_section("PRs", 10, pr_scan, "pr", "D.md"))
        self.assertIn("INCOMPLETE", text)
        self.assertIn("`#11`–`#100`", text)
        # 300 listed; of the 90 unreached numbers 88 are known issues, so at most 2 more PRs.
        self.assertIn("between 300 and 302", text)
        self.assertIn("--ticket-cap", text)


class TicketFailureIsNotEmpty(PatchedCase):
    def assert_unchecked(self, result):
        self.set_gh(lambda args: result)
        self.assertIsNone(check.collect_new_tickets({"repo": "r"}, "pr"))

    def test_nonzero_exit(self):
        self.assert_unchecked(completed("", 1, "HTTP 502"))

    def test_invalid_json(self):
        self.assert_unchecked(completed("not json"))

    def test_json_that_is_not_a_list(self):
        self.assert_unchecked(completed('{"number": 1}'))

    def test_rows_without_a_number(self):
        self.assert_unchecked(completed('[{"title": "no number"}]'))

    def test_gh_that_could_not_run(self):
        self.assert_unchecked(None)

    def test_baseline_without_a_github_url_is_unchecked(self):
        mock.patch.stopall()
        self.assertIsNone(check.collect_new_tickets({"repo": "/some/local/path"}, "pr"))

    def test_disabled_ticket_type_is_reported_not_checked_and_not_a_failure(self):
        err = "the 'o/n' repository has disabled issues"
        self.set_gh(lambda args: completed("", 1, err))
        scan = check.collect_new_tickets({"repo": "r"}, "issue")
        self.assertTrue(scan.disabled)
        text = "\n".join(check.render_ticket_section("Issues", 0, scan, "issue", "d.md"))
        self.assertIn("Not checked", text)
        self.assertNotIn("No new items", text)
        findings = check.Findings({"repo": "r"}, [], prs=check.TicketScan([], True, 1), issues=scan)
        self.assertEqual(check.exit_code(findings, strict=True), (0, None))


class RunnerFailures(unittest.TestCase):
    def test_missing_gh_executable_is_unchecked(self):
        with mock.patch.object(check.subprocess, "run", side_effect=FileNotFoundError("gh")):
            self.assertIsNone(check.run_gh(["pr", "list"]))

    def test_hung_gh_is_unchecked(self):
        with mock.patch.object(
            check.subprocess, "run", side_effect=subprocess.TimeoutExpired("gh", 1)
        ):
            self.assertIsNone(check.run_gh(["pr", "list"]))

    def test_missing_git_executable_is_a_check_error(self):
        missing = mock.patch.object(check.subprocess, "run", side_effect=FileNotFoundError("git"))
        with missing, self.assertRaisesRegex(check.UpstreamCheckError, "could not run"):
            check.run_git(["status"], Path("."))

    def test_hung_git_is_a_check_error(self):
        with (
            mock.patch.object(
                check.subprocess, "run", side_effect=subprocess.TimeoutExpired("git", 1)
            ),
            self.assertRaisesRegex(check.UpstreamCheckError, "timed out"),
        ):
            check.run_git(["fetch"], Path("."))


class SupportedPythons(unittest.TestCase):
    def test_script_parses_as_python_3_9_and_avoids_runtime_union_types(self):
        """Forks still test on 3.9: `isinstance(x, int | str)` is a TypeError there (3.10+)."""
        import ast

        source = CHECKER.read_text(encoding="utf-8")
        ast.parse(source, feature_version=(3, 9))
        self.assertNotRegex(source, r"isinstance\([^\n]*\|")
        # `datetime.UTC` / `from datetime import UTC` arrived in 3.11.
        self.assertNotRegex(source, r"import[^\n]*\bUTC\b|datetime\.UTC")


class TagParsing(unittest.TestCase):
    def test_two_part_release_tags_are_tracked(self):
        """jev-chat-jarvis upstream tags `v1.7`; dropping it exits 2 every week."""
        raw = "a" * 40 + "\trefs/tags/v1.7\n" + "b" * 40 + "\trefs/tags/global-v0.1.0\n"
        self.assertEqual(check.parse_tag_refs(raw), [((1, 7, 0), "v1.7", "a" * 40)])

    def test_highest_version_wins_and_peeled_commit_is_used(self):
        raw = (
            f"{'1' * 40}\trefs/tags/v1.9.0\n{'2' * 40}\trefs/tags/v1.10.0\n"
            f"{'3' * 40}\trefs/tags/v1.10.0^{{}}\n"
        )
        self.assertEqual(check.parse_tag_refs(raw)[-1][1:], ("v1.10.0", "3" * 40))


class PrefixedTags(unittest.TestCase):
    def test_a_prefix_selects_the_release_line_and_ignores_other_tags(self):
        """rea's upstream tags `rea-agents-6.8.0` next to unrelated tags."""
        raw = (
            f"{'1' * 40}\trefs/tags/rea-agents-6.8.0\n{'2' * 40}\trefs/tags/v9.9.9\n"
            f"{'3' * 40}\trefs/tags/rea-agents-6.10.0\n"
        )
        dotted = check.parse_tag_refs(raw.replace("rea-agents-", "rea.agents-"), "rea-agents-")
        self.assertEqual(dotted, [])  # the dots in a prefix are literal, not wildcards
        newest = check.parse_tag_refs(raw, "rea-agents-")[-1]
        self.assertEqual(newest[1:], ("rea-agents-6.10.0", "3" * 40))
        self.assertEqual([t[1] for t in check.parse_tag_refs(raw)], ["v9.9.9"])


class RunnerEdges(unittest.TestCase):
    def test_undecodable_output_does_not_kill_the_check(self):
        """One non-UTF-8 byte in a title or subject must not raise."""
        script = "import sys; sys.stdout.buffer.write(b'ok \\xff\\xfe')"
        done = check._run([sys.executable, "-c", script], None, 30)
        self.assertIn("ok", done.stdout)

    def test_default_track_is_commit(self):
        report = check.render_markdown(baseline_for("a" * 40), [])
        self.assertIn("Tracking: commit", report)


class SlugResolution(unittest.TestCase):
    def test_trailing_slash_and_dot_git_are_tolerated(self):
        """A repo URL written with a trailing slash must not turn every ticket axis 'unchecked'."""
        for url in (
            "https://github.com/o/n/",
            "https://github.com/o/n.git",
            "https://github.com/o/n.git/",
            "git@github.com:o/n.git",
        ):
            self.assertEqual(check.upstream_slug(url, None), "o/n", url)

    def test_remote_name_in_baseline_resolves_through_git(self):
        with mock.patch.object(check, "run_git", return_value="https://github.com/up/stream.git\n"):
            self.assertEqual(check.upstream_slug("upstream", Path(".")), "up/stream")
        self.assertEqual(check.upstream_slug("https://github.com/a/b", None), "a/b")
        self.assertIsNone(check.upstream_slug("upstream", None))

    def test_remote_name_reaches_git_after_end_of_options(self):
        """``git remote get-url`` takes the baseline's ``repo`` too; ``--`` keeps it from ever
        being parsed as an option, like every other git call that carries it."""
        with mock.patch.object(check, "run_git", return_value="https://github.com/a/b\n") as run:
            check.upstream_slug("upstream", Path("."))
        args = run.call_args[0][0]
        self.assertEqual(args[:2], ["remote", "get-url"])
        self.assertLess(args.index("--"), args.index("upstream"))


class ConsoleEncoding(PatchedCase):
    def assert_survives(self, encoding):
        stream = io.TextIOWrapper(io.BytesIO(), encoding=encoding)
        check.emit("| #1 | 🚀 修復 ✓ |", stream)
        stream.flush()
        self.assertIn("#1", stream.buffer.getvalue().decode(encoding))

    def test_emit_survives_cp950(self):
        """cp950 has no emoji: a crash after the report is written exits 1 = 'review needed'."""
        self.assert_survives("cp950")

    def test_emit_survives_cp1252(self):
        """cp1252 has no CJK."""
        self.assert_survives("cp1252")

    def test_emit_survives_ascii(self):
        self.assert_survives("ascii")

    def test_emit_keeps_encodable_text_exact(self):
        stream = io.TextIOWrapper(io.BytesIO(), encoding="utf-8")
        check.emit("修復 🚀", stream)
        stream.flush()
        self.assertEqual(stream.buffer.getvalue().decode("utf-8").strip(), "修復 🚀")

    def test_report_file_stays_exact_utf8(self):
        self.set_gh(fake_gh(prs=[7], titles={7: "🚀 emoji 與 中文"}))
        scan = check.collect_new_tickets({"repo": "r"}, "pr")
        findings = check.Findings(
            baseline_for("a" * 40), [], prs=scan, issues=check.TicketScan([], True, 1)
        )
        self.assertIn("🚀 emoji 與 中文", check.build_report(findings))

    def test_table_cells_cannot_break_the_table(self):
        self.assertEqual(check._cell("a|b\nc\r\nd"), "a\\|b c d")


class EndToEnd(PatchedCase):
    """Real git repositories; ``gh`` answers from fake corpora."""

    def setUp(self):
        super().setUp()
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name)
        self.upstream = root / "upstream"
        self.upstream.mkdir()
        git(self.upstream, "init", "-q", "-b", "main")
        self.first = commit(self.upstream, "a.txt", "first")
        git(root, "clone", "-q", str(self.upstream), "fork")
        self.fork = root / "fork"
        self.add_decision_log(check.DEFAULT_DECISION_LOG)
        self.report = root / "report.md"
        self.baseline_file = root / "baseline.json"

    def add_decision_log(self, relative: str):
        path = self.fork / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("# Decisions\n", encoding="utf-8")

    def write(self, sha=None, **extra):
        data = baseline_for(sha or self.first, **extra)
        data["repo"] = str(self.upstream)
        self.baseline_file.write_text(json.dumps(data), encoding="utf-8")

    def run_check(self, *flags, console=None):
        """Run ``main``; what it prints is kept in ``self.console`` instead of the test log.

        A fixture report printed into a fork's CI log reads like a real finding: the
        Antigravity-Manager "INCOMPLETE ... hit its item cap" lines came from this suite.
        """
        self.console = console if console is not None else io.StringIO()
        with contextlib.redirect_stdout(self.console), contextlib.redirect_stderr(io.StringIO()):
            return check.main(
                [
                    "--repo-dir",
                    str(self.fork),
                    "--baseline",
                    str(self.baseline_file),
                    "--output",
                    str(self.report),
                    *flags,
                ]
            )

    def stdout_text(self):
        return self.console.getvalue()

    def report_text(self):
        return self.report.read_text(encoding="utf-8")

    # -- exit codes: 0 clean, 1 strict+pending, 2 could not complete

    def test_exit_0_when_nothing_is_pending(self):
        self.write()
        self.assertEqual(self.run_check("--strict"), 0)

    def test_exit_0_without_strict_even_when_commits_are_pending(self):
        self.write()
        commit(self.upstream, "b.txt", "second")
        self.assertEqual(self.run_check(), 0)
        self.assertIn("1 upstream commit(s) require review", self.report_text())

    def test_exit_1_only_for_strict_with_pending_commits(self):
        self.write()
        commit(self.upstream, "b.txt", "second")
        self.assertEqual(self.run_check("--strict"), 1)

    def test_exit_2_when_baseline_is_missing(self):
        self.assertEqual(self.run_check("--strict"), 2)

    def test_exit_2_when_baseline_is_not_json(self):
        self.baseline_file.write_text("{nope", encoding="utf-8")
        self.assertEqual(self.run_check(), 2)

    def test_exit_2_when_gh_cannot_answer_even_if_nothing_else_is_pending(self):
        self.write()
        self.set_gh(lambda args: None)
        self.assertEqual(self.run_check(), 2)
        self.assertEqual(self.run_check("--strict"), 2)

    def test_exit_2_when_upstream_is_unreachable(self):
        self.write()
        data = json.loads(self.baseline_file.read_text(encoding="utf-8"))
        data["repo"] = str(self.upstream) + "-does-not-exist"
        self.baseline_file.write_text(json.dumps(data), encoding="utf-8")
        self.assertEqual(self.run_check("--strict"), 2)
        self.assertIn("Check failed", self.report_text())

    def test_exit_2_when_an_unexpected_exception_escapes(self):
        """An uncaught traceback exits 1 -- indistinguishable from 'review needed'."""
        self.write()
        with mock.patch.object(check, "gather", side_effect=ValueError("surprise")):
            self.assertEqual(self.run_check("--strict"), 2)

    def test_exit_2_when_upstream_rewrote_its_history(self):
        self.write()
        git(self.upstream, "commit", "-q", "--amend", "-m", "rewritten")
        self.assertEqual(self.run_check("--strict"), 2)
        self.assertIn("rewrote its history", self.report_text())

    def test_malformed_baselines_are_clean_check_errors(self):
        """A bad baseline is exit 2 with a message, never a traceback or a silent pass."""
        sha = "a" * 40
        cases = [
            "null",
            "[]",
            json.dumps(baseline_for(None)),
            json.dumps(baseline_for("z" * 40)),  # 40 characters, not hex
            json.dumps(baseline_for(sha, reviewed_pr_through="abc")),
            json.dumps(baseline_for(sha, reviewed_issue_through=-1)),
            json.dumps(baseline_for(sha, reviewed_pr_through=True)),
            json.dumps(baseline_for(sha, reviewed_pr_through=[1])),
        ]
        for content in cases:
            self.baseline_file.write_text(content, encoding="utf-8")
            self.assertEqual(self.run_check(), 2, content)
            self.assertIn("Check failed", self.report_text(), content)

    def test_baseline_saved_with_a_utf8_bom_still_loads(self):
        """Windows editors (Notepad, PowerShell 5 ``Out-File``) prepend a BOM; that is not a bad
        baseline, and exit 2 on every run would bury real check failures."""
        data = baseline_for(self.first, repo=str(self.upstream))
        self.baseline_file.write_bytes(b"\xef\xbb\xbf" + json.dumps(data).encode("utf-8"))
        self.assertEqual(self.run_check("--strict"), 0)
        self.assertNotIn("Check failed", self.report_text())

    def test_baseline_repo_shaped_like_a_git_option_never_reaches_git(self):
        """``repo`` is passed to ``git fetch``/``ls-remote``. A value such as
        ``--upload-pack=<cmd>`` would be parsed as an option and run a command; a transport
        helper (``ext::<cmd>``) or a value with whitespace/control characters is no upstream URL.
        Exit 2 as a bad baseline, before any git call sees the value."""
        seen: list[list[str]] = []
        real = check.run_git

        def recording(args, repo_dir):
            seen.append(list(args))
            return real(args, repo_dir)

        hostile = [
            "--upload-pack=touch pwned",
            "-uinject",
            "ext::sh -c touch% pwned",
            "https://example.com/a b",
            "https://example.com/a\nb",
            "",
            7,
        ]
        with mock.patch.object(check, "run_git", recording):
            for value in hostile:
                data = baseline_for(self.first, repo=value)
                self.baseline_file.write_text(json.dumps(data), encoding="utf-8")
                self.assertEqual(self.run_check("--strict"), 2, repr(value))
                self.assertIn("Check failed", self.report_text(), repr(value))
        leaked = [args for args in seen if any(str(v) in args for v in hostile if v != "")]
        self.assertEqual(leaked, [])

    def test_git_receives_the_repository_after_end_of_options(self):
        """Defence in depth beside baseline validation: every git call that takes the upstream
        as a positional argument puts ``--`` before it, so it can never be read as an option."""
        seen: list[list[str]] = []
        real = check.run_git

        def recording(args, repo_dir):
            seen.append(list(args))
            return real(args, repo_dir)

        self.write(check_branches=True, branches=[], track="release")
        git(self.upstream, "tag", "v1.0.0")
        commit(self.upstream, "b.txt", "second")
        git(self.upstream, "tag", "v1.1.0")  # a newer release: the tag fetch runs too
        with mock.patch.object(check, "run_git", recording):
            self.run_check()
        repo = str(self.upstream)
        uses = [args for args in seen if repo in args]
        self.assertTrue(uses)
        for args in uses:
            self.assertIn("--", args, args)
            self.assertLess(args.index("--"), args.index(repo), args)

    def test_numeric_string_watermarks_still_load(self):
        self.write(reviewed_pr_through="12")
        self.assertEqual(self.run_check(), 0)

    def test_garbled_git_log_output_is_a_check_error_not_a_crash(self):
        self.write()
        commit(self.upstream, "b.txt", "second")
        real = check.run_git

        def garbled(args, repo_dir):
            return "no separators here\n" if args[:1] == ["log"] else real(args, repo_dir)

        with mock.patch.object(check, "run_git", garbled):
            self.assertEqual(self.run_check("--strict"), 2)
        self.assertIn("unexpected `git log` line", self.report_text())

    def test_checking_upstream_does_not_import_its_tags_into_the_fork(self):
        """A local run must not pollute the maintainer's clone with the upstream's tags."""
        git(self.upstream, "tag", "v9.9.9", self.first)
        self.write()
        self.assertEqual(self.run_check("--strict"), 0)
        self.assertEqual(git(self.fork, "tag", "--list", "v9.9.9"), "")

    def _release_world(self, **extra):
        git(self.upstream, "tag", "app-1.0.0", self.first)
        self.write(
            track="release",
            release_tag_prefix="app-",
            ticket_cutoff="release",
            reviewed_pr_through=0,
            **extra,
        )

    def test_tickets_opened_after_the_newest_release_are_deferred_not_lost(self):
        self._release_world()
        created = {1: "2000-01-01T00:00:00Z", 2: "2999-01-01T00:00:00Z"}
        self.set_gh(fake_gh(prs=[1, 2], created=created))
        self.assertEqual(self.run_check("--strict"), 1)
        text = self.report_text()
        self.assertIn("| #1 |", text)
        self.assertNotIn("| #2 |", text)
        self.assertIn("deferred", text)

    def test_when_everything_is_after_the_release_the_check_is_clean(self):
        self._release_world()
        self.set_gh(fake_gh(prs=[2], created={2: "2999-01-01T00:00:00Z"}))
        self.assertEqual(self.run_check("--strict"), 0)

    def test_deferral_on_an_unreadable_timestamp_is_unchecked_not_hidden(self):
        self._release_world()
        self.set_gh(fake_gh(prs=[1]))  # no createdAt in the answer
        self.assertEqual(self.run_check("--strict"), 2)

    def test_without_ticket_cutoff_nothing_is_deferred(self):
        git(self.upstream, "tag", "app-1.0.0", self.first)
        self.write(track="release", release_tag_prefix="app-", reviewed_pr_through=0)
        self.set_gh(fake_gh(prs=[2], created={2: "2999-01-01T00:00:00Z"}))
        self.assertEqual(self.run_check("--strict"), 1)

    def _dated_commit(self, name, when):
        (self.upstream / name).write_text(name, encoding="utf-8")
        git(self.upstream, "add", name)
        git(self.upstream, "commit", "-q", "-m", name, when=when)
        return git(self.upstream, "rev-parse", "HEAD")

    def test_cutoff_is_the_date_of_the_newly_fetched_release(self):
        """Tickets between the old and the new release belong to the new release's review."""
        git(self.upstream, "tag", "app-1.0.0", self.first)
        new = self._dated_commit("rel.txt", "2099-06-01T00:00:00 +0000")
        git(self.upstream, "tag", "app-1.1.0", new)
        self.write(
            track="release",
            release_tag_prefix="app-",
            ticket_cutoff="release",
            reviewed_pr_through=0,
        )
        created = {1: "2050-03-01T00:00:00Z", 2: "2099-09-01T00:00:00Z"}
        self.set_gh(fake_gh(prs=[1, 2], created=created))
        self.assertEqual(self.run_check("--strict"), 1)
        text = self.report_text()
        self.assertIn("| #1 |", text)
        self.assertNotIn("| #2 |", text)

    def test_cutoff_is_the_release_commit_not_the_branch_tip(self):
        self._release_world()  # tags app-1.0.0 on the first commit
        self._dated_commit("tip.txt", "2099-12-01T00:00:00 +0000")  # untagged, newer
        self.set_gh(fake_gh(prs=[1], created={1: "2050-06-01T00:00:00Z"}))
        self.assertEqual(self.run_check("--strict"), 0)  # opened after the release: deferred

    def test_ticket_opened_exactly_at_the_cutoff_is_listed(self):
        when = "2099-01-01T00:00:00 +0000"
        edge = self._dated_commit("edge.txt", when)
        git(self.upstream, "tag", "app-1.1.0", edge)
        git(self.upstream, "tag", "app-1.0.0", self.first)
        self.write(
            track="release",
            release_tag_prefix="app-",
            ticket_cutoff="release",
            reviewed_pr_through=0,
        )
        self.set_gh(fake_gh(prs=[1], created={1: "2099-01-01T00:00:00Z"}))
        self.assertEqual(self.run_check("--strict"), 1)
        self.assertIn("| #1 |", self.report_text())

    def test_a_capped_listing_is_still_incomplete_when_a_cutoff_is_set(self):
        self._release_world()
        created = {n: "2000-01-01T00:00:00Z" for n in range(1, 151)}
        self.set_gh(fake_gh(prs=range(1, 151), created=created))
        self.assertEqual(self.run_check("--strict", "--ticket-cap", "100"), 2)

    def test_report_names_the_highest_safe_watermark_when_items_are_deferred(self):
        self._release_world()
        created = {1: "2000-01-01T00:00:00Z", 2: "2999-01-01T00:00:00Z"}
        self.set_gh(fake_gh(prs=[1, 2], created=created))
        self.run_check("--strict")
        self.assertIn("above `#1`", self.report_text())

    def test_ticket_cutoff_is_rejected_unless_it_is_release_on_the_release_track(self):
        git(self.upstream, "tag", "app-1.0.0", self.first)
        for extra in (
            {"ticket_cutoff": "release"},  # commit track
            {"track": "release", "ticket_cutoff": "Release"},
            {"track": "release", "ticket_cutoff": True},
        ):
            self.write(release_tag_prefix="app-", **extra)
            self.assertEqual(self.run_check(), 2, extra)

    def test_unknown_track_is_rejected(self):
        self.write(track="weekly")
        self.assertEqual(self.run_check(), 2)

    def test_pending_tickets_make_strict_exit_1(self):
        self.write(reviewed_pr_through=5)
        self.set_gh(fake_gh(prs=[4, 5, 6]))
        self.assertEqual(self.run_check("--strict"), 1)
        self.assertIn("| #6 |", self.report_text())

    def test_console_that_cannot_encode_the_report_still_exits_by_contract(self):
        self.write(reviewed_pr_through=0)
        self.set_gh(fake_gh(prs=[1], titles={1: "🚀 修復"}))
        console = io.TextIOWrapper(io.BytesIO(), encoding="cp950")
        # pending, not UnicodeEncodeError
        self.assertEqual(self.run_check("--strict", console=console), 1)

    # -- tracking modes

    def test_release_track_reports_only_tagged_work(self):
        git(self.upstream, "tag", "v1.0.0", self.first)
        self.write(track="release")
        commit(self.upstream, "b.txt", "untagged work")
        self.assertEqual(self.run_check("--strict"), 0)
        tagged = commit(self.upstream, "c.txt", "tagged work")
        git(self.upstream, "tag", "v1.2.3", tagged)
        self.assertEqual(self.run_check("--strict"), 1)
        self.assertIn("v1.2.3", self.report_text())

    def test_release_track_with_no_tags_is_a_failure_not_a_pass(self):
        self.write(track="release")
        self.assertEqual(self.run_check("--strict"), 2)

    def test_unrelated_history_does_not_invent_an_ahead_count(self):
        """After a squash the fork shares no ancestor with upstream; 'ahead' means nothing."""
        self.write()
        git(self.fork, "checkout", "-q", "--orphan", "squashed")
        commit(self.fork, "z.txt", "squashed root")
        self.assertEqual(self.run_check("--strict"), 0)
        self.assertIn("無共同祖先", self.report_text())

    # -- optional axes

    def test_unregistered_upstream_branch_is_reported(self):
        git(self.upstream, "branch", "release-1")
        self.write(branches=["main"], check_branches=True)
        self.assertEqual(self.run_check("--strict"), 1)
        self.assertIn("release-1", self.report_text())

    def test_registered_branch_head_that_moved_is_reported(self):
        git(self.upstream, "branch", "side")
        side = git(self.upstream, "rev-parse", "side")
        self.write(reviewed_branch_heads={"side": side})
        self.assertEqual(self.run_check("--strict"), 0)
        git(self.upstream, "checkout", "-q", "side")
        commit(self.upstream, "s.txt", "moved")
        self.assertEqual(self.run_check("--strict"), 1)

    def test_branches_list_alone_does_not_switch_the_branch_axis_on(self):
        """AIHOT and jev-chat-jarvis keep `branches` as a note; it must not start failing them."""
        git(self.upstream, "branch", "release-1")
        self.write(branches=["main"])
        self.assertEqual(self.run_check("--strict"), 0)
        self.assertNotIn("Upstream branches", self.report_text())

    def _view(self, head, state="OPEN"):
        def view(args):
            if args[:2] == ["pr", "view"]:
                body = {"state": state, "isDraft": False, "headRefOid": head}
                return completed(json.dumps(body))
            return fake_gh()(args)

        return view

    def test_monitored_pr_that_moved_is_reported(self):
        self.write(monitored=[{"item": "pr#9", "head": "a" * 40, "state": "open"}])
        self.set_gh(self._view("b" * 40))
        self.assertEqual(self.run_check("--strict"), 1)
        self.assertIn("pr#9", self.report_text())

    def test_monitored_pr_that_closed_is_reported(self):
        self.write(monitored=[{"item": "pr#9", "head": "a" * 40, "state": "open"}])
        self.set_gh(self._view("a" * 40, state="MERGED"))
        self.assertEqual(self.run_check("--strict"), 1)

    def test_monitored_pr_unchanged_is_quiet_and_unreadable_is_a_failure(self):
        self.write(monitored=[{"item": "pr#9", "head": "a" * 7, "state": "open"}])
        self.set_gh(self._view("a" * 40))
        self.assertEqual(self.run_check("--strict"), 0)
        self.set_gh(lambda args: None)
        self.assertEqual(self.run_check("--strict"), 2)

    def test_monitored_pr_that_vanished_is_reported_not_ignored(self):
        self.write(monitored=[{"item": "pr#9", "head": "a" * 40, "state": "open"}])

        def gone(args):
            if args[:2] == ["pr", "view"]:
                # Verbatim from `gh pr view 99999999 --repo cli/cli` (gh 2.x, 2026-11-20).
                message = (
                    "GraphQL: Could not resolve to a PullRequest with the number of 9. "
                    "(repository.pullRequest)"
                )
                return completed("", 1, message)
            return fake_gh()(args)

        self.set_gh(gone)
        self.assertEqual(self.run_check("--strict"), 1)
        self.assertIn("not found", self.report_text())

    def test_monitored_lookup_failure_that_says_not_found_is_unchecked_not_drift(self):
        """Only "this repository has no PR with that number" is drift. A repository that cannot
        be resolved (renamed, private, no access), a bare 404, or an answer about some other
        number says nothing about the pinned PR: exit 2 ("could not check"), never exit 1."""
        self.write(monitored=[{"item": "pr#9", "head": "a" * 40, "state": "open"}])
        failures = [
            # Verbatim from `gh pr view 1 --repo <missing repo>` (gh 2.x, 2026-11-20).
            "GraphQL: Could not resolve to a Repository with the name 'owner/name'. (repository)",
            "HTTP 404: Not Found (https://api.github.com/graphql)",
            "GraphQL: Could not resolve to a PullRequest with the number of 90. "
            "(repository.pullRequest)",
            "could not resolve host: api.github.com",
        ]
        for stderr in failures:

            def failing(args, stderr=stderr):
                if args[:2] == ["pr", "view"]:
                    return completed("", 1, stderr)
                return fake_gh()(args)

            self.set_gh(failing)
            self.assertEqual(self.run_check("--strict"), 2, stderr)
            self.assertIn("Not checked", self.report_text(), stderr)

    def test_monitored_pin_too_short_to_compare_counts_as_drift(self):
        self.write(monitored=[{"item": "pr#9", "head": "abc", "state": "open"}])
        self.set_gh(self._view("abc" + "d" * 37))
        self.assertEqual(self.run_check("--strict"), 1)

    def test_empty_branch_listing_is_a_failure_not_no_branches(self):
        self.write(check_branches=True, branches=[])
        real = check.run_git

        def fake(args, repo_dir):
            return "" if args[:2] == ["ls-remote", "--heads"] else real(args, repo_dir)

        with mock.patch.object(check, "run_git", fake):
            self.assertEqual(self.run_check("--strict"), 2)

    # -- report size: GitHub drops a step summary over 1024 KiB whole (rea: 1355k, nothing shown)

    def _huge_world(self):
        self.write(reviewed_pr_through=0)
        titles = {n: f"{'long upstream title ' * 15}#{n}" for n in range(1, 6001)}
        self.set_gh(fake_gh(prs=range(1, 6001), titles=titles))

    def test_report_too_big_for_a_step_summary_is_abridged_with_an_exact_count(self):
        self._huge_world()
        code = self.run_check("--strict", "--ticket-cap", "8000")
        self.assertEqual(code, 1)  # abridging the report never changes the verdict
        size = len(self.report.read_bytes())
        self.assertLessEqual(size, check.REPORT_BYTE_BUDGET)
        text = self.report_text()
        self.assertIn("6000 new item(s) to triage", text)
        shown = text.count("| long upstream title")
        self.assertGreater(shown, 0)
        self.assertIn(f"{6000 - shown} more item(s) not shown", text)
        self.assertIn("abridged", text)

    def test_abridged_report_still_prints_every_item_to_the_job_log(self):
        self._huge_world()
        self.run_check("--strict", "--ticket-cap", "8000")
        out = self.stdout_text()
        self.assertIn("| #1 |", out)
        self.assertIn("| #6000 |", out)
        self.assertNotIn("not shown", out)

    def test_abridging_keeps_an_incomplete_scan_at_exit_2(self):
        self._huge_world()
        self.assertEqual(self.run_check("--strict", "--ticket-cap", "5000"), 2)
        self.assertLessEqual(len(self.report.read_bytes()), check.REPORT_BYTE_BUDGET)
        self.assertIn("INCOMPLETE", self.report_text())

    def test_a_report_that_fits_is_not_abridged(self):
        self.write(reviewed_pr_through=0)
        self.set_gh(fake_gh(prs=range(1, 40)))
        self.run_check()
        self.assertNotIn("not shown", self.report_text())
        self.assertNotIn("abridged", self.report_text())

    def test_report_file_written_by_main_is_utf8_on_disk(self):
        self.write(reviewed_pr_through=0)
        self.set_gh(fake_gh(prs=[1], titles={1: "🚀 修復"}))
        self.run_check()
        self.assertIn("🚀 修復", self.report.read_bytes().decode("utf-8"))

    def test_failed_monitored_lookup_exits_2_even_when_listings_succeed(self):
        """gh answering the ticket lists but failing `pr view` must not read as 'nothing moved'."""
        self.write(monitored=[{"item": "pr#9", "head": "a" * 40, "state": "open"}])

        def flaky(args):
            if args[:2] == ["pr", "view"]:
                return completed("", 1, "HTTP 502")
            return fake_gh()(args)

        self.set_gh(flaky)
        self.assertEqual(self.run_check("--strict"), 2)

    def test_draft_pr_is_a_different_state_from_open(self):
        self.write(monitored=[{"item": "pr#9", "head": "a" * 40, "state": "open"}])

        def draft(args):
            if args[:2] == ["pr", "view"]:
                body = {"state": "OPEN", "isDraft": True, "headRefOid": "a" * 40}
                return completed(json.dumps(body))
            return fake_gh()(args)

        self.set_gh(draft)
        self.assertEqual(self.run_check("--strict"), 1)

    def test_decision_log_from_baseline_is_what_the_report_names(self):
        self.add_decision_log("docs/fork/DECISIONS.md")
        self.write(decision_log="docs/fork/DECISIONS.md", reviewed_pr_through=0)
        self.set_gh(fake_gh(prs=[1]))
        self.run_check()
        text = self.report_text()
        self.assertIn("docs/fork/DECISIONS.md", text)
        self.assertNotIn("`docs/DECISIONS.md`", text)

    def test_decision_log_that_does_not_exist_is_a_check_error_not_a_dangling_instruction(self):
        """A fork keeping its log at docs/fork/DECISIONS.md without saying so in the baseline would
        otherwise be told, every run, to record verdicts in a file that is not there -- and the
        verdicts end up nowhere. Exit 2 naming the path and the field, so the fix is obvious."""
        (self.fork / check.DEFAULT_DECISION_LOG).unlink()
        self.add_decision_log("docs/fork/DECISIONS.md")
        self.write(reviewed_pr_through=0)
        self.set_gh(fake_gh(prs=[1]))
        self.assertEqual(self.run_check(), 2)
        text = self.report_text()
        self.assertIn("Check failed", text)
        self.assertIn(check.DEFAULT_DECISION_LOG, text)
        self.assertIn("decision_log", text)
        # An explicit decision_log that is missing is the same failure.
        self.write(decision_log="docs/elsewhere/DECISIONS.md")
        self.assertEqual(self.run_check(), 2)
        self.assertIn("docs/elsewhere/DECISIONS.md", self.report_text())

    def test_decision_log_must_be_a_relative_path_string(self):
        for value in ("", 7, None, ["docs/DECISIONS.md"]):
            self.write(decision_log=value)
            self.assertEqual(self.run_check(), 2, repr(value))
            self.assertIn("Check failed", self.report_text(), repr(value))

    def test_decision_log_outside_the_repository_is_rejected_even_if_the_file_exists(self):
        """The report sends verdicts to this path; one that is absolute or climbs out of the
        repository records them somewhere the fork does not version (and the existence check
        would be answered by a file outside it). Exit 2 as a bad baseline."""
        outside = self.fork.parent / "OUTSIDE.md"
        outside.write_text("# not the fork's\n", encoding="utf-8")
        hostile = [
            str(outside),  # absolute, existing
            outside.as_posix(),
            "../OUTSIDE.md",
            "docs/../../OUTSIDE.md",
            "/etc/passwd",
            "C:/Windows/win.ini",
            "C:\\Windows\\win.ini",
            "C:OUTSIDE.md",  # drive-relative
            "\\\\server\\share\\DECISIONS.md",
            "//server/share/DECISIONS.md",
        ]
        for value in hostile:
            self.write(decision_log=value)
            self.assertEqual(self.run_check(), 2, value)
            self.assertIn("decision_log", self.report_text(), value)

    def test_decision_log_relative_paths_inside_the_repository_still_load(self):
        self.add_decision_log("docs/fork/DECISIONS.md")
        for value in ("docs/fork/DECISIONS.md", "./docs/DECISIONS.md", "docs/fork/../DECISIONS.md"):
            self.write(decision_log=value)
            self.assertEqual(self.run_check("--strict"), 0, value)

    def test_baseline_with_a_short_sha_is_rejected(self):
        self.write(sha="abc1234")
        self.assertEqual(self.run_check(), 2)

    def test_malformed_monitored_entry_is_rejected(self):
        self.write(monitored=[{"item": "issue#1"}])
        self.assertEqual(self.run_check(), 2)


class _Response:
    def __init__(self, body: bytes, status: int = 200):
        self.status, self._body = status, body

    def read(self):
        return self._body

    def __enter__(self):
        return self

    def __exit__(self, *exc):
        return False


class Website(unittest.TestCase):
    base = baseline_for("a" * 40, website="https://example.invalid", reviewed_website_version="1")

    def test_version_change_is_pending(self):
        reply = _Response(b'{"version": "2"}')
        with mock.patch.object(check.urllib.request, "urlopen", return_value=reply):
            info = check.check_upstream_website(self.base)
        self.assertTrue(check.pending(check.Findings(self.base, [], website=info)))

    def test_unchanged_version_is_not_pending(self):
        reply = _Response(b'{"version": "1"}')
        with mock.patch.object(check.urllib.request, "urlopen", return_value=reply):
            info = check.check_upstream_website(self.base)
        self.assertFalse(check.pending(check.Findings(self.base, [], website=info)))

    def test_payload_without_a_usable_version_is_not_read_as_a_version(self):
        # `{}` against an empty reviewed version compared equal: "not readable" read as "unchanged".
        base = dict(self.base, reviewed_website_version="")
        for body in (b"{}", b'{"version": 2}', b'{"version": "  "}', b"[]"):
            patch = mock.patch.object(check.urllib.request, "urlopen", return_value=_Response(body))
            with self.subTest(body=body), patch:
                info = check.check_upstream_website(base)
                self.assertIn("error", info)
                self.assertIn("Not checked", "\n".join(check.render_website_section(info)))

    def test_unreachable_site_is_reported_not_checked(self):
        with mock.patch.object(check.urllib.request, "urlopen", side_effect=OSError("down")):
            info = check.check_upstream_website(self.base)
        self.assertIn("error", info)
        self.assertIn("Not checked", "\n".join(check.render_website_section(info)))

    def test_unreachable_site_exits_2_not_0(self):
        findings = check.Findings(
            self.base,
            [],
            prs=check.TicketScan([], True, 1),
            issues=check.TicketScan([], True, 1),
            website={"url": "u", "error": "down"},
        )
        self.assertEqual(check.exit_code(findings, strict=True)[0], 2)

    def test_no_website_in_baseline_means_no_axis(self):
        self.assertIsNone(check.check_upstream_website({}))


if __name__ == "__main__":
    unittest.main()
