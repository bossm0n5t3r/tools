use std::cmp::Ordering;

use super::version::Version;

pub(super) struct JavaVersion<'a> {
    pub(super) version: Version,
    pub(super) provider: &'a str,
    build: Vec<u64>,
}

impl<'a> JavaVersion<'a> {
    pub(super) fn parse(raw: &'a str) -> Option<Self> {
        let (name, provider) = raw.rsplit_once('-')?;
        if !provider.starts_with(|character: char| character.is_ascii_alphabetic())
            || !provider.bytes().all(|byte| byte.is_ascii_alphanumeric())
        {
            return None;
        }

        let version = Version::parse_with_raw(name, raw)?;
        let build = name.split_once('+').map_or("", |(_, metadata)| {
            metadata
                .split_once('-')
                .map_or(metadata, |(build, _)| build)
        });
        let build = if build.is_empty() {
            Vec::new()
        } else {
            build
                .split('.')
                .map(str::parse)
                .collect::<Result<_, _>>()
                .ok()?
        };

        Some(Self {
            version,
            provider,
            build,
        })
    }

    pub(super) fn compare(&self, other: &Self) -> Ordering {
        self.version
            .compare_precedence(&other.version)
            .then_with(|| self.build.cmp(&other.build))
            .then_with(|| self.version.raw.cmp(&other.version.raw))
    }
}

#[cfg(test)]
mod tests {
    use super::JavaVersion;

    #[test]
    fn extracts_provider_major_and_numeric_build_without_losing_the_original_name() {
        let version = JavaVersion::parse("21.0.12+1.1-tem").unwrap();
        assert_eq!(version.provider, "tem");
        assert_eq!(version.version.major(), 21);
        assert_eq!(version.build, [1, 1]);
        assert_eq!(version.version.raw, "21.0.12+1.1-tem");
    }

    #[test]
    fn compares_prerelease_before_build_and_build_components_as_numbers() {
        let latest = JavaVersion::parse("25.0.5.1+1.10-amzn").unwrap();
        let older_build = JavaVersion::parse("25.0.5.1+1.2-amzn").unwrap();
        let release = JavaVersion::parse("25.0.5.1-amzn").unwrap();
        let early_access = JavaVersion::parse("25.0.5.1-ea+99-amzn").unwrap();

        assert!(latest.compare(&older_build).is_gt());
        assert!(older_build.compare(&release).is_gt());
        assert!(release.compare(&early_access).is_gt());
    }
}
