use std::cmp::Ordering;

#[derive(Clone)]
pub(super) struct Version {
    pub(super) raw: String,
    major: u64,
    minor: u64,
    patch: u64,
    revision: u64,
    prerelease: Option<String>,
}

impl Version {
    pub(super) fn major(&self) -> u64 {
        self.major
    }

    pub(super) fn parse(name: &str) -> Option<Self> {
        Self::parse_with_raw(name, name)
    }

    pub(super) fn parse_with_raw(name: &str, raw: &str) -> Option<Self> {
        let mut release_and_build = name.splitn(2, '+');
        let release = release_and_build.next()?;
        if let Some(build) = release_and_build.next()
            && !build.split('.').all(Self::is_identifier)
        {
            return None;
        }

        let mut core_and_prerelease = release.splitn(2, '-');
        let mut core = core_and_prerelease.next()?.split('.');
        let major = Self::parse_number(core.next()?)?;
        let minor = Self::parse_number(core.next().unwrap_or("0"))?;
        let patch = Self::parse_number(core.next().unwrap_or("0"))?;
        let revision = Self::parse_number(core.next().unwrap_or("0"))?;
        if core.next().is_some() {
            return None;
        }

        let prerelease = core_and_prerelease.next();
        if let Some(prerelease) = prerelease
            && !prerelease.split('.').all(|identifier| {
                Self::is_identifier(identifier)
                    && !(Self::is_numeric(identifier)
                        && identifier.len() > 1
                        && identifier.starts_with('0'))
            })
        {
            return None;
        }

        Some(Self {
            raw: raw.to_owned(),
            major,
            minor,
            patch,
            revision,
            prerelease: prerelease.map(str::to_owned),
        })
    }

    pub(super) fn compare(&self, other: &Self) -> Ordering {
        self.compare_precedence(other)
            .then_with(|| self.raw.cmp(&other.raw))
    }

    pub(super) fn compare_precedence(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch, self.revision)
            .cmp(&(other.major, other.minor, other.patch, other.revision))
            .then_with(|| self.compare_prerelease(other))
    }

    fn parse_number(number: &str) -> Option<u64> {
        if !Self::is_numeric(number) || (number.len() > 1 && number.starts_with('0')) {
            return None;
        }
        number.parse().ok()
    }

    fn is_identifier(identifier: &str) -> bool {
        !identifier.is_empty()
            && identifier
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
    }

    fn is_numeric(identifier: &str) -> bool {
        !identifier.is_empty() && identifier.bytes().all(|byte| byte.is_ascii_digit())
    }

    fn compare_prerelease(&self, other: &Self) -> Ordering {
        let (Some(left), Some(right)) = (&self.prerelease, &other.prerelease) else {
            return self.prerelease.is_none().cmp(&other.prerelease.is_none());
        };

        let mut right_identifiers = right.split('.');
        for left in left.split('.') {
            let Some(right) = right_identifiers.next() else {
                return Ordering::Greater;
            };
            let ordering = match (Self::is_numeric(left), Self::is_numeric(right)) {
                (true, true) => left.len().cmp(&right.len()).then_with(|| left.cmp(right)),
                (true, false) => Ordering::Less,
                (false, true) => Ordering::Greater,
                (false, false) => left.cmp(right),
            };
            if ordering != Ordering::Equal {
                return ordering;
            }
        }

        if right_identifiers.next().is_some() {
            Ordering::Less
        } else {
            Ordering::Equal
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Version;

    #[test]
    fn sorts_numeric_components_and_prereleases() {
        let mut versions = ["2.9.9", "2.10.1-rc.2", "2.10", "2.10.1-rc.10", "2.10.1"]
            .map(|name| Version::parse(name).unwrap());

        versions.sort_unstable_by(|left, right| right.compare(left));

        assert_eq!(
            versions.map(|version| version.raw),
            ["2.10.1", "2.10.1-rc.10", "2.10.1-rc.2", "2.10", "2.9.9"]
        );
    }

    #[test]
    fn normalizes_short_versions_without_changing_the_name() {
        let version = Version::parse("8.14-rc-1+sdk").unwrap();

        assert_eq!((version.major, version.minor, version.patch), (8, 14, 0));
        assert_eq!(version.revision, 0);
        assert_eq!(version.prerelease.as_deref(), Some("rc-1"));
        assert_eq!(version.raw, "8.14-rc-1+sdk");
    }

    #[test]
    fn sorts_fourth_components_numerically_before_prereleases() {
        let mut versions = ["4.0.2.1", "4.0.2", "4.0.2.10-rc.1", "4.0.2.10"]
            .map(|name| Version::parse(name).unwrap());

        versions.sort_unstable_by(|left, right| right.compare(left));

        assert_eq!(
            versions.map(|version| version.raw),
            ["4.0.2.10", "4.0.2.10-rc.1", "4.0.2.1", "4.0.2"]
        );
    }

    #[test]
    fn rejects_invalid_components_and_accepts_build_metadata() {
        for name in [
            "8.14.1.2.3",
            "8.14.1.02",
            "1..2",
            "01.2.3",
            "1.2.3-rc.01",
            "1.2.3-",
            "1.2.3+",
        ] {
            assert!(Version::parse(name).is_none(), "accepted {name}");
        }
        assert!(Version::parse("1.2.3+001").is_some());
    }
}
