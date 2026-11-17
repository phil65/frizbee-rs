from __future__ import annotations

import pytest

import frizbee_rs


class TestMatchList:
    def test_basic(self):
        results = frizbee_rs.match_list("fBr", ["fooBar", "foo_bar", "prelude"])
        assert len(results) == 2
        # fooBar should score higher (camelCase bonus)
        assert results[0].index == 0
        assert results[1].index == 1

    def test_empty_needle(self):
        results = frizbee_rs.match_list("", ["foo", "bar", "baz"])
        assert len(results) == 3
        # All items returned with score 0
        for r in results:
            assert r.score == 0

    def test_empty_haystacks(self):
        results = frizbee_rs.match_list("foo", [])
        assert results == []

    def test_no_match(self):
        results = frizbee_rs.match_list("xyz", ["foo", "bar"])
        assert results == []

    def test_exact_match(self):
        results = frizbee_rs.match_list("foo", ["foo", "foobar", "baz"])
        exact = [r for r in results if r.exact]
        assert len(exact) == 1
        assert exact[0].index == 0

    def test_sorted_by_default(self):
        results = frizbee_rs.match_list("foo", ["afoo", "foo", "foooo"])
        # Best match first
        assert results[0].score >= results[-1].score

    def test_unsorted(self):
        cfg = frizbee_rs.Config(sort=False)
        results = frizbee_rs.match_list("foo", ["xfoo", "foo", "foobar"], config=cfg)
        assert len(results) == 3


class TestMatchListIndices:
    def test_basic(self):
        results = frizbee_rs.match_list_indices("fb", ["fooBar", "baz"])
        assert len(results) >= 1
        r = results[0]
        assert isinstance(r.indices, list)
        assert all(isinstance(i, int) for i in r.indices)

    def test_indices_point_to_matched_chars(self):
        results = frizbee_rs.match_list_indices("fb", ["foobar"])
        assert len(results) == 1
        r = results[0]
        haystack = "foobar"
        # Each index should be a valid position in the haystack
        for idx in r.indices:
            assert 0 <= idx < len(haystack)


class TestMatchListParallel:
    def test_basic(self):
        results = frizbee_rs.match_list_parallel(
            "foo", ["foo", "foobar", "baz"], threads=2
        )
        assert len(results) == 2

    def test_matches_sequential(self):
        haystacks = ["fooBar", "foo_bar", "prelude", "println!"]
        seq = frizbee_rs.match_list("fBr", haystacks)
        par = frizbee_rs.match_list_parallel("fBr", haystacks, threads=2)
        assert len(seq) == len(par)
        for s, p in zip(seq, par):
            assert s.index == p.index
            assert s.score == p.score

    def test_default_threads(self):
        # threads=None should use available parallelism
        results = frizbee_rs.match_list_parallel("foo", ["foo", "bar"])
        assert len(results) == 1


class TestConfig:
    def test_defaults(self):
        cfg = frizbee_rs.Config()
        assert cfg.max_typos == 0
        assert cfg.sort is True
        assert isinstance(cfg.scoring, frizbee_rs.Scoring)

    def test_max_typos_none(self):
        cfg = frizbee_rs.Config(max_typos=None)
        assert cfg.max_typos is None
        # With unlimited typos, more items match
        strict = frizbee_rs.match_list("fBr", ["fooBar", "prelude"])
        loose = frizbee_rs.match_list("fBr", ["fooBar", "prelude"], config=cfg)
        assert len(loose) >= len(strict)

    def test_max_typos_filters(self):
        no_typos = frizbee_rs.Config(max_typos=0)
        results = frizbee_rs.match_list("fBr", ["fooBar", "prelude"], config=no_typos)
        # "prelude" doesn't contain all chars of "fBr", should be filtered
        indices = {r.index for r in results}
        assert 0 in indices  # fooBar matches

    def test_custom_scoring(self):
        scoring = frizbee_rs.Scoring(exact_match_bonus=100)
        cfg = frizbee_rs.Config(scoring=scoring)
        results = frizbee_rs.match_list("foo", ["foo", "foobar"], config=cfg)
        exact = next(r for r in results if r.exact)
        non_exact = next(r for r in results if not r.exact)
        assert exact.score > non_exact.score

    def test_repr(self):
        cfg = frizbee_rs.Config()
        r = repr(cfg)
        assert "Config" in r
        assert "max_typos" in r

    def test_new_option_defaults(self):
        cfg = frizbee_rs.Config()
        assert cfg.casing == "ignore"
        assert cfg.unicode == "smart"
        assert cfg.matching == "fuzzy"

    def test_casing_smart(self):
        cfg = frizbee_rs.Config(casing="smart")
        results = frizbee_rs.match_list("fBr", ["fooBar", "foo_bar"], config=cfg)
        assert [r.index for r in results] == [0]

    def test_matching_prefix(self):
        cfg = frizbee_rs.Config(matching="prefix")
        results = frizbee_rs.match_list("foo", ["foobar", "barfoo"], config=cfg)
        assert [r.index for r in results] == [0]

    def test_matching_substring(self):
        cfg = frizbee_rs.Config(matching="substring")
        results = frizbee_rs.match_list("oba", ["foobar", "fxoxbxa"], config=cfg)
        assert [r.index for r in results] == [0]

    def test_invalid_option(self):
        with pytest.raises(ValueError):
            frizbee_rs.Config(casing="nope")
        with pytest.raises(ValueError):
            frizbee_rs.Config(matching="nope")
        with pytest.raises(ValueError):
            frizbee_rs.Config(unicode="nope")


class TestScoring:
    def test_defaults(self):
        s = frizbee_rs.Scoring()
        assert s.match_score > 0
        assert s.mismatch_penalty > 0
        assert s.gap_open_penalty > 0
        assert s.gap_extend_penalty > 0

    def test_custom_values(self):
        s = frizbee_rs.Scoring(match_score=20, prefix_bonus=50)
        assert s.match_score == 20
        assert s.prefix_bonus == 50
        # Other values should be defaults
        assert s.mismatch_penalty == frizbee_rs.Scoring().mismatch_penalty

    def test_repr(self):
        s = frizbee_rs.Scoring()
        r = repr(s)
        assert "Scoring" in r
        assert "match_score" in r


class TestMatcher:
    def test_basic(self):
        m = frizbee_rs.Matcher("fBr")
        results = m.match_list(["fooBar", "foo_bar", "prelude"])
        assert len(results) == 2

    def test_with_config(self):
        cfg = frizbee_rs.Config(max_typos=None)
        m = frizbee_rs.Matcher("fBr", config=cfg)
        results = m.match_list(["fooBar", "foo_bar", "prelude"])
        assert len(results) == 3

    def test_set_needle(self):
        m = frizbee_rs.Matcher("foo")
        r1 = m.match_list(["foobar", "bazqux"])
        assert len(r1) == 1

        m.set_needle("baz")
        r2 = m.match_list(["foobar", "bazqux"])
        assert len(r2) == 1
        assert r2[0].index == 1

    def test_set_config(self):
        m = frizbee_rs.Matcher("xyz")
        r1 = m.match_list(["xylophone"])
        assert len(r1) == 0

        m.set_config(frizbee_rs.Config(max_typos=None))
        r2 = m.match_list(["xylophone"])
        assert len(r2) == 1

    def test_match_list_indices(self):
        m = frizbee_rs.Matcher("fb")
        results = m.match_list_indices(["foobar"])
        assert len(results) == 1
        assert isinstance(results[0].indices, list)

    def test_repr(self):
        m = frizbee_rs.Matcher("hello")
        assert "hello" in repr(m)


class TestMatch:
    def test_attributes(self):
        results = frizbee_rs.match_list("foo", ["foo"])
        r = results[0]
        assert isinstance(r.score, int)
        assert isinstance(r.index, int)
        assert isinstance(r.exact, bool)
        assert r.exact is True
        assert r.index == 0
        assert r.score > 0

    def test_repr(self):
        results = frizbee_rs.match_list("foo", ["foo"])
        r = repr(results[0])
        assert "Match" in r
        assert "score=" in r


class TestMatchIndices:
    def test_attributes(self):
        results = frizbee_rs.match_list_indices("foo", ["foo"])
        r = results[0]
        assert isinstance(r.score, int)
        assert isinstance(r.index, int)
        assert isinstance(r.exact, bool)
        assert isinstance(r.indices, list)
        assert r.exact is True

    def test_repr(self):
        results = frizbee_rs.match_list_indices("foo", ["foo"])
        r = repr(results[0])
        assert "MatchIndices" in r
        assert "indices=" in r
