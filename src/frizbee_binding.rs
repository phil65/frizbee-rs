use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

// ── Scoring ──────────────────────────────────────────────────────────

#[pyclass(name = "Scoring", frozen, from_py_object)]
#[derive(Debug, Clone)]
pub struct PyScoring {
    #[pyo3(get)]
    pub match_score: u16,
    #[pyo3(get)]
    pub mismatch_penalty: u16,
    #[pyo3(get)]
    pub gap_open_penalty: u16,
    #[pyo3(get)]
    pub gap_extend_penalty: u16,
    #[pyo3(get)]
    pub prefix_bonus: u16,
    #[pyo3(get)]
    pub capitalization_bonus: u16,
    #[pyo3(get)]
    pub matching_case_bonus: u16,
    #[pyo3(get)]
    pub exact_match_bonus: u16,
    #[pyo3(get)]
    pub delimiter_bonus: u16,
}

#[pymethods]
impl PyScoring {
    #[new]
    #[pyo3(signature = (
        match_score = None,
        mismatch_penalty = None,
        gap_open_penalty = None,
        gap_extend_penalty = None,
        prefix_bonus = None,
        capitalization_bonus = None,
        matching_case_bonus = None,
        exact_match_bonus = None,
        delimiter_bonus = None,
    ))]
    #[allow(clippy::too_many_arguments)]
    fn new(
        match_score: Option<u16>,
        mismatch_penalty: Option<u16>,
        gap_open_penalty: Option<u16>,
        gap_extend_penalty: Option<u16>,
        prefix_bonus: Option<u16>,
        capitalization_bonus: Option<u16>,
        matching_case_bonus: Option<u16>,
        exact_match_bonus: Option<u16>,
        delimiter_bonus: Option<u16>,
    ) -> Self {
        let defaults = frizbee::Scoring::default();
        PyScoring {
            match_score: match_score.unwrap_or(defaults.match_score),
            mismatch_penalty: mismatch_penalty.unwrap_or(defaults.mismatch_penalty),
            gap_open_penalty: gap_open_penalty.unwrap_or(defaults.gap_open_penalty),
            gap_extend_penalty: gap_extend_penalty.unwrap_or(defaults.gap_extend_penalty),
            prefix_bonus: prefix_bonus.unwrap_or(defaults.prefix_bonus),
            capitalization_bonus: capitalization_bonus.unwrap_or(defaults.capitalization_bonus),
            matching_case_bonus: matching_case_bonus.unwrap_or(defaults.matching_case_bonus),
            exact_match_bonus: exact_match_bonus.unwrap_or(defaults.exact_match_bonus),
            delimiter_bonus: delimiter_bonus.unwrap_or(defaults.delimiter_bonus),
        }
    }

    fn __repr__(&self) -> String {
        format!(
            "Scoring(match_score={}, mismatch_penalty={}, gap_open_penalty={}, gap_extend_penalty={}, \
             prefix_bonus={}, capitalization_bonus={}, matching_case_bonus={}, exact_match_bonus={}, \
             delimiter_bonus={})",
            self.match_score,
            self.mismatch_penalty,
            self.gap_open_penalty,
            self.gap_extend_penalty,
            self.prefix_bonus,
            self.capitalization_bonus,
            self.matching_case_bonus,
            self.exact_match_bonus,
            self.delimiter_bonus,
        )
    }
}

impl From<&PyScoring> for frizbee::Scoring {
    fn from(s: &PyScoring) -> Self {
        frizbee::Scoring {
            match_score: s.match_score,
            mismatch_penalty: s.mismatch_penalty,
            gap_open_penalty: s.gap_open_penalty,
            gap_extend_penalty: s.gap_extend_penalty,
            prefix_bonus: s.prefix_bonus,
            capitalization_bonus: s.capitalization_bonus,
            matching_case_bonus: s.matching_case_bonus,
            exact_match_bonus: s.exact_match_bonus,
            delimiter_bonus: s.delimiter_bonus,
        }
    }
}

// ── Config ───────────────────────────────────────────────────────────

fn parse_casing(s: &str) -> PyResult<frizbee::CaseMatching> {
    match s {
        "ignore" => Ok(frizbee::CaseMatching::Ignore),
        "smart" => Ok(frizbee::CaseMatching::Smart),
        "respect" => Ok(frizbee::CaseMatching::Respect),
        _ => Err(PyValueError::new_err(format!(
            "invalid casing {s:?}, expected 'ignore', 'smart' or 'respect'"
        ))),
    }
}

fn parse_unicode(s: &str) -> PyResult<frizbee::UnicodeMatching> {
    match s {
        "ignore" => Ok(frizbee::UnicodeMatching::Ignore),
        "smart" => Ok(frizbee::UnicodeMatching::Smart),
        "always" => Ok(frizbee::UnicodeMatching::Always),
        _ => Err(PyValueError::new_err(format!(
            "invalid unicode {s:?}, expected 'ignore', 'smart' or 'always'"
        ))),
    }
}

fn parse_matching(s: &str) -> PyResult<frizbee::Matching> {
    match s {
        "fuzzy" => Ok(frizbee::Matching::Fuzzy),
        "exact" => Ok(frizbee::Matching::Exact),
        "prefix" => Ok(frizbee::Matching::Prefix),
        "suffix" => Ok(frizbee::Matching::Suffix),
        "substring" => Ok(frizbee::Matching::Substring),
        _ => Err(PyValueError::new_err(format!(
            "invalid matching {s:?}, expected 'fuzzy', 'exact', 'prefix', 'suffix' or 'substring'"
        ))),
    }
}

#[pyclass(name = "Config", frozen, from_py_object)]
#[derive(Debug, Clone)]
pub struct PyConfig {
    #[pyo3(get)]
    pub max_typos: Option<u16>,
    #[pyo3(get)]
    pub sort: bool,
    #[pyo3(get)]
    pub casing: String,
    #[pyo3(get)]
    pub unicode: String,
    #[pyo3(get)]
    pub matching: String,
    #[pyo3(get)]
    pub scoring: PyScoring,
    inner: frizbee::Config,
}

#[pymethods]
impl PyConfig {
    #[new]
    #[pyo3(signature = (
        max_typos = Some(0),
        sort = true,
        scoring = None,
        casing = "ignore",
        unicode = "smart",
        matching = "fuzzy",
    ))]
    fn new(
        max_typos: Option<u16>,
        sort: bool,
        scoring: Option<PyScoring>,
        casing: &str,
        unicode: &str,
        matching: &str,
    ) -> PyResult<Self> {
        let scoring = scoring.unwrap_or_else(|| {
            PyScoring::new(None, None, None, None, None, None, None, None, None)
        });
        let inner = frizbee::Config {
            max_typos,
            casing: parse_casing(casing)?,
            unicode: parse_unicode(unicode)?,
            matching: parse_matching(matching)?,
            sort: if sort {
                frizbee::SortStrategy::ScoreThenIndexAsc
            } else {
                frizbee::SortStrategy::IndexAsc
            },
            scoring: (&scoring).into(),
        };
        Ok(PyConfig {
            max_typos,
            sort,
            casing: casing.to_string(),
            unicode: unicode.to_string(),
            matching: matching.to_string(),
            scoring,
            inner,
        })
    }

    fn __repr__(&self) -> String {
        format!(
            "Config(max_typos={}, sort={}, casing={:?}, unicode={:?}, matching={:?})",
            self.max_typos
                .map(|t| t.to_string())
                .unwrap_or("None".to_string()),
            if self.sort { "True" } else { "False" },
            self.casing,
            self.unicode,
            self.matching,
        )
    }
}

impl From<&PyConfig> for frizbee::Config {
    fn from(c: &PyConfig) -> Self {
        c.inner.clone()
    }
}

/// Config used when none is passed from Python. Differs from
/// `frizbee::Config::default()` by ignoring case, matching pre-0.13 behavior.
fn default_config() -> frizbee::Config {
    frizbee::Config::default().casing(frizbee::CaseMatching::Ignore)
}

fn resolve_config(config: Option<&PyConfig>) -> frizbee::Config {
    config.map(|c| c.into()).unwrap_or_else(default_config)
}

// ── Match ────────────────────────────────────────────────────────────

#[pyclass(name = "Match", frozen, from_py_object)]
#[derive(Debug, Clone)]
pub struct PyMatch {
    #[pyo3(get)]
    pub score: u16,
    #[pyo3(get)]
    pub index: u32,
    #[pyo3(get)]
    pub exact: bool,
}

#[pymethods]
impl PyMatch {
    fn __repr__(&self) -> String {
        format!(
            "Match(score={}, index={}, exact={})",
            self.score,
            self.index,
            if self.exact { "True" } else { "False" },
        )
    }
}

impl From<frizbee::Match> for PyMatch {
    fn from(m: frizbee::Match) -> Self {
        PyMatch {
            score: m.score,
            index: m.index,
            exact: m.exact,
        }
    }
}

// ── MatchIndices ─────────────────────────────────────────────────────

#[pyclass(name = "MatchIndices", frozen, from_py_object)]
#[derive(Debug, Clone)]
pub struct PyMatchIndices {
    #[pyo3(get)]
    pub score: u16,
    #[pyo3(get)]
    pub index: u32,
    #[pyo3(get)]
    pub exact: bool,
    #[pyo3(get)]
    pub indices: Vec<u32>,
}

#[pymethods]
impl PyMatchIndices {
    fn __repr__(&self) -> String {
        format!(
            "MatchIndices(score={}, index={}, exact={}, indices={:?})",
            self.score,
            self.index,
            if self.exact { "True" } else { "False" },
            self.indices,
        )
    }
}

impl From<frizbee::MatchIndices> for PyMatchIndices {
    fn from(m: frizbee::MatchIndices) -> Self {
        PyMatchIndices {
            score: m.score,
            index: m.index,
            exact: m.exact,
            indices: m.indices,
        }
    }
}

// ── Matcher (stateful) ───────────────────────────────────────────────

#[pyclass(name = "Matcher")]
pub struct PyMatcher {
    // Boxed: `frizbee::Matcher` is over-aligned (64 bytes) for SIMD, which
    // exceeds the alignment Python guarantees for pyclass object storage.
    inner: Box<frizbee::Matcher>,
    needle: String,
}

#[pymethods]
impl PyMatcher {
    #[new]
    #[pyo3(signature = (needle, config = None))]
    fn new(needle: &str, config: Option<&PyConfig>) -> Self {
        let cfg = resolve_config(config);
        PyMatcher {
            inner: Box::new(frizbee::Matcher::new(needle, &cfg)),
            needle: needle.to_string(),
        }
    }

    fn set_needle(&mut self, needle: &str) {
        self.inner.set_pattern(needle);
        self.needle = needle.to_string();
    }

    fn set_config(&mut self, config: &PyConfig) {
        self.inner.set_config(config.into());
    }

    #[pyo3(signature = (haystacks))]
    fn match_list(&mut self, haystacks: Vec<String>) -> Vec<PyMatch> {
        self.inner
            .match_list(&haystacks)
            .into_iter()
            .map(PyMatch::from)
            .collect()
    }

    #[pyo3(signature = (haystacks))]
    fn match_list_indices(&mut self, haystacks: Vec<String>) -> Vec<PyMatchIndices> {
        self.inner
            .match_list_indices(&haystacks)
            .into_iter()
            .map(PyMatchIndices::from)
            .collect()
    }

    fn __repr__(&self) -> String {
        format!("Matcher(needle={:?})", self.needle)
    }
}

// ── Free functions ───────────────────────────────────────────────────

#[pyfunction]
#[pyo3(name = "match_list", signature = (needle, haystacks, config = None))]
pub fn py_match_list(
    needle: &str,
    haystacks: Vec<String>,
    config: Option<&PyConfig>,
) -> Vec<PyMatch> {
    let cfg = resolve_config(config);
    frizbee::Matcher::new(needle, &cfg)
        .match_list(&haystacks)
        .into_iter()
        .map(PyMatch::from)
        .collect()
}

#[pyfunction]
#[pyo3(name = "match_list_indices", signature = (needle, haystacks, config = None))]
pub fn py_match_list_indices(
    needle: &str,
    haystacks: Vec<String>,
    config: Option<&PyConfig>,
) -> Vec<PyMatchIndices> {
    let cfg = resolve_config(config);
    frizbee::Matcher::new(needle, &cfg)
        .match_list_indices(&haystacks)
        .into_iter()
        .map(PyMatchIndices::from)
        .collect()
}

#[pyfunction]
#[pyo3(name = "match_list_parallel", signature = (needle, haystacks, config = None, threads = None))]
pub fn py_match_list_parallel(
    needle: &str,
    haystacks: Vec<String>,
    config: Option<&PyConfig>,
    threads: Option<usize>,
) -> Vec<PyMatch> {
    let cfg = resolve_config(config);
    let num_threads = threads.unwrap_or_else(|| {
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4)
    });
    frizbee::Matcher::new(needle, &cfg)
        .match_list_parallel(&haystacks, num_threads)
        .into_iter()
        .map(PyMatch::from)
        .collect()
}
