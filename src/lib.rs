//! Detection of languages from Unicode codepoints.

#[cfg(test)]
mod tests;

include!(concat!(env!("OUT_DIR"), "/data.rs"));

/// A context.
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct Context {}

struct Record {
    code: &'static str,
    name: Option<&'static str>,
    script: &'static str,
    // The total number of codepoints in the ranges.
    total: usize,
    ranges: &'static [[u32; 2]],
    capitalized_ranges: &'static [[u32; 2]],
    number_ranges: &'static [[u32; 2]],
    punctuation_ranges: &'static [[u32; 2]],
}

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
            for (count, record) in counts.iter_mut().zip(DATA) {
                let ranges = record.ranges;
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
            .filter(|(record, count)| {
                *count > 0 && *count as f64 / record.total as f64 >= threshold
            })
            .map(|(record, count)| Language {
                code: record.code,
                name: record.name,
                script: record.script,
                count,
                total: record.total,
            })
            .collect::<Vec<_>>()
    }

    /// Iterate over all languages along with the ranges of the Unicode codepoints of their
    /// letters in lowercase, uppercase, and titlecase.
    ///
    /// The languages are sorted by code, and the count of each one equals its total, which is
    /// the number of codepoints in the ranges. Each range is closed, containing both the first
    /// and the last codepoint, as in detection. The ranges are sorted and do not overlap. The
    /// detection goes by the letters in lowercase only.
    pub fn iter_letters(&self) -> impl Iterator<Item = (Language, &'static [[u32; 2]])> + use<> {
        iterate(|record| record.capitalized_ranges)
    }

    /// Iterate over all languages along with the ranges of the Unicode codepoints of their
    /// numbers, which are the digits and the symbols that go with them.
    ///
    /// It is the same as [`Context::iter_letters`] except for the ranges, and the count and the total of
    /// each language are given accordingly. A language without numbers of its own has those of
    /// the language that it derives from or, failing that, those common to all languages.
    pub fn iter_numbers(&self) -> impl Iterator<Item = (Language, &'static [[u32; 2]])> + use<> {
        iterate(|record| record.number_ranges)
    }

    /// Iterate over all languages along with the ranges of the Unicode codepoints of their
    /// punctuation.
    ///
    /// It is the same as [`Context::iter_letters`] except for the ranges, and the count and the total of
    /// each language are given accordingly. A language without punctuation of its own has that
    /// of the language that it derives from or, failing that, that common to all languages.
    pub fn iter_punctuation(
        &self,
    ) -> impl Iterator<Item = (Language, &'static [[u32; 2]])> + use<> {
        iterate(|record| record.punctuation_ranges)
    }

    /// Iterate over the ranges of the Unicode codepoints of whitespace, which is the same for all
    /// languages.
    ///
    /// Each range is closed, containing both the first and the last codepoint. The ranges are
    /// sorted and do not overlap.
    pub fn iter_whitespace(&self) -> impl Iterator<Item = [u32; 2]> + use<> {
        WHITESPACE.iter().copied()
    }
}

fn iterate<F>(select: F) -> impl Iterator<Item = (Language, &'static [[u32; 2]])> + use<F>
where
    F: Fn(&Record) -> &'static [[u32; 2]],
{
    DATA.iter().map(move |record| {
        let ranges = select(record);
        let total = ranges
            .iter()
            .map(|[start, end]| (end - start + 1) as usize)
            .sum();
        let language = Language {
            code: record.code,
            name: record.name,
            script: record.script,
            count: total,
            total,
        };
        (language, ranges)
    })
}
