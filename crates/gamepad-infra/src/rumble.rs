//! Rumble playback (spec 009, ADR-0009).
//!
//! gilrs' force feedback server rewrites the effect of every open device each
//! 50 ms, even at rest. Over Bluetooth those writes queue up and a test starts
//! seconds late, so on Linux it is disabled and one evdev effect lasting the whole
//! test is played instead (FR-009-06). Other platforms use gilrs.

pub(crate) use platform::{Playing, USES_GILRS, play};

/// What to play.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Request {
    /// Strong motor magnitude.
    pub strong: u16,
    /// Weak motor magnitude.
    pub weak: u16,
    /// Duration in milliseconds.
    pub duration_ms: u32,
}

#[cfg(target_os = "linux")]
mod platform {
    use super::Request;
    use evdev::{Device, FFEffect, FFEffectData, FFEffectKind, FFReplay, FFTrigger};
    use gilrs::{GamepadId, Gilrs, LinuxGamepadExt};
    use std::io;

    /// Whether gilrs' own force feedback server must run.
    pub(crate) const USES_GILRS: bool = false;

    /// A running effect; dropping it stops the motors. The effect is declared first
    /// so it is erased before its device closes.
    pub(crate) struct Playing {
        _effect: FFEffect,
        _device: Device,
    }

    /// Plays `request` on `gamepad`.
    pub(crate) fn play(
        gilrs: &mut Gilrs,
        gamepad: GamepadId,
        request: Request,
    ) -> io::Result<Playing> {
        let mut device = Device::open(gilrs.gamepad(gamepad).devpath())?;
        let mut effect = device.upload_ff_effect(effect_data(request))?;
        effect.play(1)?;
        Ok(Playing {
            _effect: effect,
            _device: device,
        })
    }

    fn effect_data(request: Request) -> FFEffectData {
        FFEffectData {
            direction: 0,
            trigger: FFTrigger::default(),
            replay: FFReplay {
                length: u16::try_from(request.duration_ms).unwrap_or(u16::MAX),
                delay: 0,
            },
            kind: FFEffectKind::Rumble {
                strong_magnitude: request.strong,
                weak_magnitude: request.weak,
            },
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn one_effect_covers_the_whole_test_without_delay() {
            // FR-009-06
            let data = effect_data(Request {
                strong: 40_000,
                weak: 20_000,
                duration_ms: 3000,
            });
            assert_eq!(
                data.replay,
                FFReplay {
                    length: 3000,
                    delay: 0
                }
            );
            assert_eq!(
                data.kind,
                FFEffectKind::Rumble {
                    strong_magnitude: 40_000,
                    weak_magnitude: 20_000
                }
            );
        }
    }
}

#[cfg(not(target_os = "linux"))]
mod platform {
    use super::Request;
    use gilrs::ff::{BaseEffect, BaseEffectType, Effect, EffectBuilder, Error, Replay, Ticks};
    use gilrs::{GamepadId, Gilrs};

    /// Whether gilrs' own force feedback server must run.
    pub(crate) const USES_GILRS: bool = true;

    /// A running effect; dropping it stops the motors.
    pub(crate) type Playing = Effect;

    /// Plays `request` on `gamepad`.
    pub(crate) fn play(
        gilrs: &mut Gilrs,
        gamepad: GamepadId,
        request: Request,
    ) -> Result<Playing, Error> {
        let effect = |kind| BaseEffect {
            kind,
            scheduling: Replay {
                play_for: Ticks::from_ms(request.duration_ms),
                ..Default::default()
            },
            ..Default::default()
        };
        let effect = EffectBuilder::new()
            .add_effect(effect(BaseEffectType::Strong {
                magnitude: request.strong,
            }))
            .add_effect(effect(BaseEffectType::Weak {
                magnitude: request.weak,
            }))
            .gamepads(&[gamepad])
            .finish(gilrs)?;
        effect.play()?;
        Ok(effect)
    }
}
