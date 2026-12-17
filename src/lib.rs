//! Detection of languages from Unicode codepoints.

#![allow(clippy::type_complexity)]

#[cfg(test)]
mod tests;

include!(concat!(env!("OUT_DIR"), "/data.rs"));

/// A context.
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct Context {}

/// A language.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Language {
    /// The BCP 47 tag.
    pub code: &'static str,
    /// The proper name in English, if known.
    pub name: Option<&'static str>,
    /// The ISO 15924 code of the script.
    pub script: &'static str,
    /// The number of codepoints found in the language.
    pub count: usize,
    /// The total number of codepoints in the language.
    pub total: usize,
}

impl Context {
    /// Detect languages given ranges of Unicode codepoints.
    ///
    /// Each range is closed, containing both the first and the last codepoint. A single codepoint
    /// is given as a range whose ends coincide. The ranges should not overlap.
    ///
    /// The threshold is the minimum share of the codepoints of a language, from zero to one, that
    /// should be found for the language to be reported. The languages are sorted by code.
    pub fn detect<T>(&self, codepoints: T, threshold: f64) -> Vec<Language>
    where
        T: IntoIterator<Item = [u32; 2]>,
    {
        let mut counts = vec![0; DATA.len()];
        for [start, end] in codepoints {
            for (count, (.., ranges, _)) in counts.iter_mut().zip(DATA) {
                // The ranges are sorted and do not overlap; skip those lying before.
                let index = ranges.partition_point(|[_, upper]| *upper < start);
                for [lower, upper] in ranges[index..].iter().cloned() {
                    // The rest lies beyond.
                    if end < lower {
                        break;
                    }
                    *count += (end.min(upper) - start.max(lower) + 1) as usize;
                }
            }
        }
        DATA.iter()
            .zip(counts)
            .filter(|((.., total, _, _), count)| {
                *count > 0 && *count as f64 / *total as f64 >= threshold
            })
            .map(|(&(code, name, script, total, _, _), count)| Language {
                code,
                name,
                script,
                count,
                total,
            })
            .collect::<Vec<_>>()
    }

    /// Iterate over all languages along with the ranges of their Unicode codepoints.
    ///
    /// The languages are sorted by code, and the count of each one equals its total. Each range is
    /// closed, containing both the first and the last codepoint, as in detection. The ranges are
    /// sorted and do not overlap. They are what the detection goes by, which has the letters in
    /// lowercase only.
    pub fn iter(&self) -> impl Iterator<Item = (Language, &'static [[u32; 2]])> + use<> {
        DATA.iter().map(|&(code, name, script, total, ranges, _)| {
            let language = Language {
                code,
                name,
                script,
                count: total,
                total,
            };
            (language, ranges)
        })
    }

    /// Iterate over all languages along with the ranges of their Unicode codepoints capitalized.
    ///
    /// It is the same as [`Context::iter`] except for the ranges also having the uppercase and
    /// titlecase forms of the letters, and the count and the total of each language are given
    /// accordingly.
    pub fn iter_capitalized(
        &self,
    ) -> impl Iterator<Item = (Language, &'static [[u32; 2]])> + use<> {
        DATA.iter().map(|&(code, name, script, _, _, ranges)| {
            let total = ranges
                .iter()
                .map(|[start, end]| (end - start + 1) as usize)
                .sum();
            let language = Language {
                code,
                name,
                script,
                count: total,
                total,
            };
            (language, ranges)
        })
    }
}
