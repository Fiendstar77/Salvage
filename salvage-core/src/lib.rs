//! Shared types for Salvage nodes and telemetry.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tier {
    SubBase,
    Deck0,
    Deck1,
    Deck2,
    Deck3,
    Deck4,
    Deck5,
    SideTower,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NodeArchitecture {
    X86,
    X86_64,
    Armv7,
    AArch64,
}

impl NodeArchitecture {
    /// Interpret common Linux architecture names.
    pub fn from_linux_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "x86" | "i386" | "i486" | "i586" | "i686" => Some(Self::X86),
            "x86_64" | "amd64" => Some(Self::X86_64),
            "armv7" | "armv7l" => Some(Self::Armv7),
            "aarch64" | "arm64" => Some(Self::AArch64),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::X86 => "x86",
            Self::X86_64 => "x86_64",
            Self::Armv7 => "armv7",
            Self::AArch64 => "aarch64",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NodeState {
    Cold,
    RailEnergized,
    Booting,
    Ready,
    ThermalThrottle,
    Quarantined,
}

impl NodeState {
    /// Returns the next state only when the transition is permitted.
    ///
    /// Active nodes can be shut down or quarantined; quarantined nodes must
    /// return to Cold before restarting.
    pub fn transition(self, next: Self) -> Result<Self, InvalidTransition> {
        let allowed = matches!(
            (self, next),
            (Self::Cold, Self::RailEnergized)
                | (
                    Self::RailEnergized,
                    Self::Booting | Self::Cold | Self::Quarantined
                )
                | (Self::Booting, Self::Ready | Self::Cold | Self::Quarantined)
                | (
                    Self::Ready,
                    Self::ThermalThrottle | Self::Cold | Self::Quarantined
                )
                | (
                    Self::ThermalThrottle,
                    Self::Ready | Self::Cold | Self::Quarantined
                )
                | (Self::Quarantined, Self::Cold)
        );
        if allowed {
            Ok(next)
        } else {
            Err(InvalidTransition {
                from: self,
                to: next,
            })
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidTransition {
    pub from: NodeState,
    pub to: NodeState,
}

impl std::fmt::Display for InvalidTransition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "invalid node transition: {:?} -> {:?}",
            self.from, self.to
        )
    }
}

impl std::error::Error for InvalidTransition {}

#[derive(Debug, Clone, PartialEq)]
pub struct DeckTemperature {
    pub tier: Tier,
    pub celsius: f64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FanRpm {
    pub fan_id: String,
    pub rpm: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SpyTelemetryFrame {
    pub rail_voltage_volts: f64,
    pub rail_current_amps: f64,
    pub deck_temperatures: Vec<DeckTemperature>,
    pub fan_rpms: Vec<FanRpm>,
    pub teg_harvest_watts: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transitions_are_explicit_and_deterministic() {
        use NodeState::*;
        let states = [
            Cold,
            RailEnergized,
            Booting,
            Ready,
            ThermalThrottle,
            Quarantined,
        ];
        let allowed = [
            (Cold, RailEnergized),
            (RailEnergized, Booting),
            (RailEnergized, Cold),
            (RailEnergized, Quarantined),
            (Booting, Ready),
            (Booting, Cold),
            (Booting, Quarantined),
            (Ready, ThermalThrottle),
            (Ready, Cold),
            (Ready, Quarantined),
            (ThermalThrottle, Ready),
            (ThermalThrottle, Cold),
            (ThermalThrottle, Quarantined),
            (Quarantined, Cold),
        ];
        for from in states {
            for to in states {
                let expected = if allowed.contains(&(from, to)) {
                    Ok(to)
                } else {
                    Err(InvalidTransition { from, to })
                };
                assert_eq!(from.transition(to), expected);
            }
        }
    }

    #[test]
    fn linux_architectures_are_recognized() {
        for (name, arch) in [
            ("i686", NodeArchitecture::X86),
            ("x86_64", NodeArchitecture::X86_64),
            ("armv7l", NodeArchitecture::Armv7),
            ("aarch64", NodeArchitecture::AArch64),
        ] {
            assert_eq!(NodeArchitecture::from_linux_name(name), Some(arch));
            assert_eq!(NodeArchitecture::from_linux_name(arch.as_str()), Some(arch));
        }
        assert_eq!(NodeArchitecture::from_linux_name("riscv64"), None);
    }

    #[test]
    fn telemetry_carries_all_measurements() {
        let frame = SpyTelemetryFrame {
            rail_voltage_volts: 48.0,
            rail_current_amps: 2.5,
            deck_temperatures: vec![DeckTemperature {
                tier: Tier::Deck0,
                celsius: 42.0,
            }],
            fan_rpms: vec![FanRpm {
                fan_id: "fan0".into(),
                rpm: 1200,
            }],
            teg_harvest_watts: 3.5,
        };
        assert_eq!(frame.deck_temperatures[0].tier, Tier::Deck0);
        assert_eq!(frame.fan_rpms[0].rpm, 1200);
        assert_eq!(frame.rail_voltage_volts * frame.rail_current_amps, 120.0);
        assert_eq!(frame.teg_harvest_watts, 3.5);
    }
}
