//! Linux hardware discovery and local fingerprint storage.

use rusqlite::{Connection, OptionalExtension, params};
use salvage_core::NodeArchitecture;
use std::io;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, PartialEq)]
pub struct ThermalReading {
    pub zone: String,
    pub sensor_type: Option<String>,
    pub celsius: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NodeFingerprint {
    pub hostname: String,
    pub architecture: Option<NodeArchitecture>,
    pub cpu_model: Option<String>,
    pub kernel_release: Option<String>,
    pub temperatures: Vec<ThermalReading>,
}

fn command_output(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program)
        .args(args)
        .env("LC_ALL", "C")
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8(output.stdout).ok()?;
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

fn lscpu_field<'a>(output: &'a str, field: &str) -> Option<&'a str> {
    output.lines().find_map(|line| {
        let (key, value) = line.split_once(':')?;
        let value = value.trim();
        (key.trim() == field && !value.is_empty()).then_some(value)
    })
}

fn architecture(lscpu: Option<&str>, uname: Option<&str>) -> Option<NodeArchitecture> {
    lscpu
        .and_then(|output| lscpu_field(output, "Architecture"))
        .and_then(NodeArchitecture::from_linux_name)
        .or_else(|| uname.and_then(NodeArchitecture::from_linux_name))
}

/// Read Linux thermal zones; unavailable or malformed individual zones are skipped.
pub fn read_thermal_zones(path: impl AsRef<Path>) -> io::Result<Vec<ThermalReading>> {
    let entries = match std::fs::read_dir(path) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut readings = Vec::new();
    for entry in entries {
        let entry = entry?;
        let zone = entry.file_name().to_string_lossy().into_owned();
        if !zone
            .strip_prefix("thermal_zone")
            .is_some_and(|suffix| !suffix.is_empty() && suffix.bytes().all(|b| b.is_ascii_digit()))
        {
            continue;
        }
        let path = entry.path();
        let Some(millidegrees) = std::fs::read_to_string(path.join("temp"))
            .ok()
            .and_then(|text| text.trim().parse::<i64>().ok())
        else {
            continue;
        };
        let sensor_type = std::fs::read_to_string(path.join("type"))
            .ok()
            .map(|text| text.trim().to_owned())
            .filter(|text| !text.is_empty());
        readings.push(ThermalReading {
            zone,
            sensor_type,
            celsius: millidegrees as f64 / 1000.0,
        });
    }
    readings.sort_by(|a, b| a.zone.cmp(&b.zone));
    Ok(readings)
}

/// Collect a fingerprint from the local Linux host.
pub fn probe() -> io::Result<NodeFingerprint> {
    let hostname = std::fs::read_to_string("/proc/sys/kernel/hostname")
        .ok()
        .map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty())
        .or_else(|| command_output("uname", &["-n"]))
        .ok_or_else(|| io::Error::other("unable to determine hostname"))?;
    let lscpu = command_output("lscpu", &[]);
    let uname_arch = command_output("uname", &["-m"]);
    Ok(NodeFingerprint {
        hostname,
        architecture: architecture(lscpu.as_deref(), uname_arch.as_deref()),
        cpu_model: lscpu
            .as_deref()
            .and_then(|output| lscpu_field(output, "Model name"))
            .map(str::to_owned),
        kernel_release: command_output("uname", &["-r"]),
        temperatures: read_thermal_zones("/sys/class/thermal")?,
    })
}

pub struct FingerprintStore {
    connection: Connection,
}

impl FingerprintStore {
    pub fn open(path: impl AsRef<Path>) -> rusqlite::Result<Self> {
        let connection = Connection::open(path)?;
        connection.execute_batch(
            "CREATE TABLE IF NOT EXISTS fingerprints (
                hostname TEXT PRIMARY KEY NOT NULL,
                architecture TEXT,
                cpu_model TEXT,
                kernel_release TEXT
            );
            CREATE TABLE IF NOT EXISTS thermal_readings (
                hostname TEXT NOT NULL,
                zone TEXT NOT NULL,
                sensor_type TEXT,
                celsius REAL NOT NULL,
                PRIMARY KEY (hostname, zone),
                FOREIGN KEY (hostname) REFERENCES fingerprints(hostname)
            );",
        )?;
        Ok(Self { connection })
    }

    /// Atomically replace a host's fingerprint and its thermal readings.
    pub fn save(&mut self, fingerprint: &NodeFingerprint) -> rusqlite::Result<()> {
        let transaction = self.connection.transaction()?;
        transaction.execute(
            "INSERT INTO fingerprints (hostname, architecture, cpu_model, kernel_release)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(hostname) DO UPDATE SET architecture=excluded.architecture,
                 cpu_model=excluded.cpu_model, kernel_release=excluded.kernel_release",
            params![
                fingerprint.hostname,
                fingerprint.architecture.map(NodeArchitecture::as_str),
                fingerprint.cpu_model,
                fingerprint.kernel_release
            ],
        )?;
        transaction.execute(
            "DELETE FROM thermal_readings WHERE hostname = ?1",
            [&fingerprint.hostname],
        )?;
        for reading in &fingerprint.temperatures {
            transaction.execute(
                "INSERT INTO thermal_readings (hostname, zone, sensor_type, celsius)
                 VALUES (?1, ?2, ?3, ?4)",
                params![
                    fingerprint.hostname,
                    reading.zone,
                    reading.sensor_type,
                    reading.celsius
                ],
            )?;
        }
        transaction.commit()
    }

    pub fn get(&self, hostname: &str) -> rusqlite::Result<Option<NodeFingerprint>> {
        let _snapshot = self.connection.unchecked_transaction()?;
        let fingerprint = self
            .connection
            .query_row(
                "SELECT hostname, architecture, cpu_model, kernel_release
             FROM fingerprints WHERE hostname = ?1",
                [hostname],
                |row| {
                    let name: Option<String> = row.get(1)?;
                    let architecture = name
                        .map(|name| {
                            NodeArchitecture::from_linux_name(&name).ok_or_else(|| {
                                rusqlite::Error::FromSqlConversionFailure(
                                    1,
                                    rusqlite::types::Type::Text,
                                    format!("unknown architecture: {name}").into(),
                                )
                            })
                        })
                        .transpose()?;
                    Ok(NodeFingerprint {
                        hostname: row.get(0)?,
                        architecture,
                        cpu_model: row.get(2)?,
                        kernel_release: row.get(3)?,
                        temperatures: Vec::new(),
                    })
                },
            )
            .optional()?;
        let Some(mut fingerprint) = fingerprint else {
            return Ok(None);
        };
        let mut statement = self.connection.prepare(
            "SELECT zone, sensor_type, celsius FROM thermal_readings
             WHERE hostname = ?1 ORDER BY zone",
        )?;
        fingerprint.temperatures = statement
            .query_map([hostname], |row| {
                Ok(ThermalReading {
                    zone: row.get(0)?,
                    sensor_type: row.get(1)?,
                    celsius: row.get(2)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        Ok(Some(fingerprint))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_ID: AtomicU64 = AtomicU64::new(0);

    struct TempDir(std::path::PathBuf);

    impl TempDir {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "salvage-probe-{}-{}",
                std::process::id(),
                NEXT_ID.fetch_add(1, Ordering::Relaxed)
            ));
            std::fs::create_dir(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn fingerprint() -> NodeFingerprint {
        NodeFingerprint {
            hostname: "node-1".into(),
            architecture: Some(NodeArchitecture::Armv7),
            cpu_model: Some("example".into()),
            kernel_release: Some("6.0".into()),
            temperatures: vec![ThermalReading {
                zone: "thermal_zone0".into(),
                sensor_type: Some("cpu".into()),
                celsius: 42.5,
            }],
        }
    }

    #[test]
    fn parses_lscpu_and_falls_back_to_uname() {
        let lscpu = "Architecture:  x86_64\nModel name:  Example CPU\n";
        assert_eq!(lscpu_field(lscpu, "Model name"), Some("Example CPU"));
        assert_eq!(
            architecture(Some(lscpu), Some("armv7l")),
            Some(NodeArchitecture::X86_64)
        );
        assert_eq!(
            architecture(None, Some("armv7l")),
            Some(NodeArchitecture::Armv7)
        );
        assert_eq!(
            architecture(Some("Architecture: unknown"), Some("aarch64")),
            Some(NodeArchitecture::AArch64)
        );
        assert_eq!(architecture(None, Some("unknown")), None);
    }

    #[test]
    fn reads_thermal_zones_and_ignores_invalid_entries() {
        let dir = TempDir::new();
        for zone in [
            "thermal_zone0",
            "thermal_zone1",
            "thermal_zone2",
            "cooling_device0",
        ] {
            std::fs::create_dir(dir.0.join(zone)).unwrap();
        }
        std::fs::write(dir.0.join("thermal_zone0/temp"), "42500\n").unwrap();
        std::fs::write(dir.0.join("thermal_zone0/type"), "cpu\n").unwrap();
        std::fs::write(dir.0.join("thermal_zone1/temp"), "-1000").unwrap();
        std::fs::write(dir.0.join("thermal_zone2/temp"), "invalid").unwrap();
        std::fs::write(dir.0.join("cooling_device0/temp"), "50000").unwrap();
        assert_eq!(
            read_thermal_zones(&dir.0).unwrap(),
            vec![
                ThermalReading {
                    zone: "thermal_zone0".into(),
                    sensor_type: Some("cpu".into()),
                    celsius: 42.5
                },
                ThermalReading {
                    zone: "thermal_zone1".into(),
                    sensor_type: None,
                    celsius: -1.0
                },
            ]
        );
        assert!(
            read_thermal_zones(dir.0.join("missing"))
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn persists_and_updates_fingerprints_across_connections() {
        let dir = TempDir::new();
        let path = dir.0.join("nodes.db");
        let mut expected = fingerprint();
        {
            let mut store = FingerprintStore::open(&path).unwrap();
            assert_eq!(store.get("missing").unwrap(), None);
            store.save(&expected).unwrap();
        }
        let mut store = FingerprintStore::open(&path).unwrap();
        assert_eq!(
            store.get(&expected.hostname).unwrap(),
            Some(expected.clone())
        );
        expected.architecture = None;
        expected.cpu_model = None;
        expected.temperatures.clear();
        store.save(&expected).unwrap();
        assert_eq!(store.get(&expected.hostname).unwrap(), Some(expected));
    }

    #[test]
    fn failed_save_rolls_back_fingerprint_and_readings() {
        let mut store = FingerprintStore::open(":memory:").unwrap();
        let original = fingerprint();
        store.save(&original).unwrap();
        let mut invalid = original.clone();
        invalid.cpu_model = Some("changed".into());
        invalid.temperatures.push(invalid.temperatures[0].clone());
        assert!(store.save(&invalid).is_err());
        assert_eq!(store.get(&original.hostname).unwrap(), Some(original));
    }
}
