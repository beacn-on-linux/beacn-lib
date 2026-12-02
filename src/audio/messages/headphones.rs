use crate::audio::messages::{BeacnSubMessage, DeviceMessageType, Message, VERSION_MIN_ALL};

use crate::manager::DeviceType;
use crate::types::sealed::Sealed;
use crate::types::{BeacnValue, Percent, ReadBeacn, WriteBeacn, read_value, write_value};
use crate::version::VersionNumber;
use crate::{MIC_CLASS_COMPLIANT_VERSION, generate_range, message_group};
use byteorder::{ByteOrder, LittleEndian};
use enum_map::Enum;
use nusb::transfer::Recipient::Device;
use serde::{Deserialize, Serialize};
use strum::{EnumIter, IntoEnumIterator};

message_group!(
    pub enum Headphones {
        HeadphoneLevel() -> HPLevel,
        MicMonitor() -> HPMicMonitorLevel,
        StudioMicMonitor() -> HPMicMonitorLevel,
        MicChannelsLinked() -> bool,
        StudioChannelsLinked() -> bool,
        MicOutputGain() -> HPMicOutputGain,
        HeadphoneType() -> HeadphoneTypes,
        FXEnabled() -> bool,
        StudioDriverless() -> bool,
        MicClassCompliant() -> bool,
        StudioMonitorLink1() -> bool,
        StudioMonitorLink1Volume() -> Percent,
        MicFromLoopback() -> bool,
    }
);

impl BeacnSubMessage for Headphones {
    fn get_device_message_type(&self) -> DeviceMessageType {
        match self {
            Headphones::GetMicMonitor => DeviceMessageType::BeacnMic,
            Headphones::MicMonitor(_) => DeviceMessageType::BeacnMic,
            Headphones::GetStudioMicMonitor => DeviceMessageType::BeacnStudio,
            Headphones::StudioMicMonitor(_) => DeviceMessageType::BeacnStudio,
            Headphones::GetMicChannelsLinked => DeviceMessageType::BeacnMic,
            Headphones::MicChannelsLinked(_) => DeviceMessageType::BeacnMic,
            Headphones::GetStudioChannelsLinked => DeviceMessageType::BeacnStudio,
            Headphones::StudioChannelsLinked(_) => DeviceMessageType::BeacnStudio,
            Headphones::GetStudioDriverless => DeviceMessageType::BeacnStudio,
            Headphones::StudioDriverless(_) => DeviceMessageType::BeacnStudio,
            Headphones::GetMicClassCompliant => DeviceMessageType::BeacnMic,
            Headphones::MicClassCompliant(_) => DeviceMessageType::BeacnMic,
            Headphones::StudioMonitorLink1Volume(_) => DeviceMessageType::BeacnStudio,
            Headphones::GetStudioMonitorLink1Volume => DeviceMessageType::BeacnStudio,
            Headphones::StudioMonitorLink1(_) => DeviceMessageType::BeacnStudio,
            Headphones::GetStudioMonitorLink1 => DeviceMessageType::BeacnStudio,
            _ => DeviceMessageType::Common,
        }
    }

    fn get_message_minimum_version(&self) -> VersionNumber {
        match self {
            Headphones::GetMicClassCompliant | Headphones::MicClassCompliant(_) => {
                MIC_CLASS_COMPLIANT_VERSION
            }
            _ => VERSION_MIN_ALL,
        }
    }

    fn is_device_message_set(&self) -> bool {
        self.is_message_set()
    }

    fn to_beacn_key(&self, _: VersionNumber) -> [u8; 2] {
        match self {
            Headphones::HeadphoneLevel(_) | Headphones::GetHeadphoneLevel => [0x04, 0x00],
            Headphones::MicMonitor(_) | Headphones::GetMicMonitor => [0x06, 0x00],
            Headphones::StudioMicMonitor(_) | Headphones::GetStudioMicMonitor => [0x07, 0x00],
            Headphones::MicChannelsLinked(_) | Headphones::GetMicChannelsLinked => [0x07, 0x00],
            Headphones::StudioChannelsLinked(_) | Headphones::GetStudioChannelsLinked => {
                [0x08, 0x00]
            }
            Headphones::MicOutputGain(_) | Headphones::GetMicOutputGain => [0x10, 0x00],
            Headphones::HeadphoneType(_) | Headphones::GetHeadphoneType => [0x11, 0x00],
            Headphones::FXEnabled(_) | Headphones::GetFXEnabled => [0x12, 0x00],
            Headphones::StudioDriverless(_)
            | Headphones::GetStudioDriverless
            | Headphones::MicClassCompliant(_)
            | Headphones::GetMicClassCompliant => [0x14, 0x00],
            Headphones::StudioMonitorLink1Volume(_) | Headphones::GetStudioMonitorLink1Volume => {
                [0x15, 0x00]
            }
            Headphones::StudioMonitorLink1(_) | Headphones::GetStudioMonitorLink1 => [0x16, 0x00],
            Headphones::MicFromLoopback(_) | Headphones::GetMicFromLoopback => [0x0F, 0x00],
        }
    }

    fn to_beacn_value(&self, _: VersionNumber) -> BeacnValue {
        match self {
            Headphones::HeadphoneLevel(v) => write_value(v),
            Headphones::MicMonitor(v) => write_value(v),
            Headphones::StudioMicMonitor(v) => write_value(v),
            Headphones::MicChannelsLinked(v) => v.write_beacn(),
            Headphones::StudioChannelsLinked(v) => v.write_beacn(),
            Headphones::MicOutputGain(v) => write_value(v),
            Headphones::HeadphoneType(v) => v.write_beacn(),
            Headphones::FXEnabled(v) => v.write_beacn(),
            Headphones::StudioDriverless(v) => {
                if v == &true {
                    DeviceMode::Compliancy.write_beacn()
                } else {
                    DeviceMode::StudioDefault.write_beacn()
                }
            }
            Headphones::MicClassCompliant(v) => {
                if v == &true {
                    DeviceMode::Compliancy.write_beacn()
                } else {
                    DeviceMode::MicDefault.write_beacn()
                }
            }
            Headphones::StudioMonitorLink1(v) => (!v).write_beacn(),
            Headphones::StudioMonitorLink1Volume(v) => {
                // This one's kinda weird, the value is between 0 (100%) and -100 (0%), so
                // we'll do the direct translation here, after validating it
                let _validation = write_value(v);
                (v.0 - 100.0).write_beacn()
            }
            Headphones::MicFromLoopback(v) => v.write_beacn(),
            _ => panic!("Attempted to get Value on Setter"),
        }
    }

    fn from_beacn(key: [u8; 2], value: BeacnValue, dev: DeviceType, _: VersionNumber) -> Self {
        match key[0] {
            0x04 => Self::HeadphoneLevel(read_value(&value)),
            0x06 => Self::MicMonitor(read_value(&value)),
            0x07 => match dev {
                DeviceType::BeacnMic => Self::MicChannelsLinked(bool::read_beacn(&value)),
                DeviceType::BeacnStudio => Self::StudioMicMonitor(read_value(&value)),
                _ => panic!("This isn't an Audio Device!"),
            },
            0x08 => Self::StudioChannelsLinked(bool::read_beacn(&value)),
            0x10 => Self::MicOutputGain(read_value(&value)),
            0x11 => Self::HeadphoneType(HeadphoneTypes::read_beacn(&value)),
            0x12 => Self::FXEnabled(bool::read_beacn(&value)),
            0x14 => {
                // The values on this are a little ominous, it's technically an enum, but it's
                // also a boolean,
                let mode = DeviceMode::read_beacn(&value);
                match dev {
                    DeviceType::BeacnMic => {
                        if mode == DeviceMode::MicDefault {
                            Self::MicClassCompliant(false)
                        } else {
                            Self::MicClassCompliant(true)
                        }
                    }
                    DeviceType::BeacnStudio => {
                        if mode == DeviceMode::StudioDefault {
                            Self::StudioDriverless(false)
                        } else {
                            Self::StudioDriverless(true)
                        }
                    }
                    _ => panic!("This isn't an Audio Device!"),
                }
            }
            0x15 => {
                // Opposite to writing, adjust from -100..0 to 0..100
                let value = f32::read_beacn(&value) + 100.0;
                Self::StudioMonitorLink1Volume(Percent::from(value))
            }
            0x16 => Self::StudioMonitorLink1(!bool::read_beacn(&value)),
            0x0F => Self::MicFromLoopback(bool::read_beacn(&value)),
            _ => panic!("Unexpected Key: {}", key[0]),
        }
    }

    fn generate_fetch_message(device_type: DeviceType, version: VersionNumber) -> Vec<Message> {
        let mut messages = vec![
            Message::Headphones(Headphones::GetHeadphoneLevel),
            Message::Headphones(Headphones::GetMicOutputGain),
            Message::Headphones(Headphones::GetHeadphoneType),
            Message::Headphones(Headphones::GetFXEnabled),
            Message::Headphones(Headphones::GetMicFromLoopback),
        ];
        match device_type {
            DeviceType::BeacnMic => {
                messages.push(Message::Headphones(Headphones::GetMicMonitor));
                messages.push(Message::Headphones(Headphones::GetMicChannelsLinked));

                if version >= MIC_CLASS_COMPLIANT_VERSION {
                    messages.push(Message::Headphones(Headphones::GetMicClassCompliant));
                }
            }
            DeviceType::BeacnStudio => {
                messages.push(Message::Headphones(Headphones::GetStudioMicMonitor));
                messages.push(Message::Headphones(Headphones::GetStudioChannelsLinked));
                messages.push(Message::Headphones(Headphones::GetStudioDriverless));

                messages.push(Message::Headphones(Headphones::GetStudioMonitorLink1Volume));
                messages.push(Message::Headphones(Headphones::GetStudioMonitorLink1));
            }
            _ => panic!("This isn't an Audio Device!"),
        }

        messages
    }
}

generate_range!(HPLevel, f32, -70.0..=0.0);
generate_range!(HPMicMonitorLevel, f32, -100.0..=6.0);
generate_range!(HPMicOutputGain, f32, 0.0..=12.0);

#[derive(
    Default, Copy, Clone, Hash, Enum, EnumIter, Debug, Eq, PartialEq, Serialize, Deserialize,
)]
pub enum HeadphoneTypes {
    #[default]
    LineLevel = 0x00,
    NormalPower = 0x01,
    HighImpedance = 0x02,
    InEarMonitors = 0x03,
}

impl Sealed for HeadphoneTypes {}
impl WriteBeacn for HeadphoneTypes {
    fn write_beacn(&self) -> BeacnValue {
        let mut buf = [0; 4];
        LittleEndian::write_u32(&mut buf, *self as u8 as u32);
        buf
    }
}

impl ReadBeacn for HeadphoneTypes {
    fn read_beacn(buf: &BeacnValue) -> Self {
        let value = LittleEndian::read_u32(buf);
        for var in Self::iter() {
            if var as u32 == value {
                return var;
            }
        }
        panic!("Could not Find Value");
    }
}

#[derive(Default, Copy, Clone, Hash, Enum, EnumIter, Debug, Eq, PartialEq)]
pub enum DeviceMode {
    #[default]
    Compliancy = 0x00,
    StudioDefault = 0x01,
    MicDefault = 0x02,
}
impl Sealed for DeviceMode {}
impl WriteBeacn for DeviceMode {
    fn write_beacn(&self) -> BeacnValue {
        let mut buf = [0; 4];
        LittleEndian::write_u32(&mut buf, *self as u8 as u32);
        buf
    }
}

impl ReadBeacn for DeviceMode {
    fn read_beacn(buf: &BeacnValue) -> Self {
        let value = LittleEndian::read_u32(buf);
        for var in Self::iter() {
            if var as u32 == value {
                return var;
            }
        }
        panic!("Could not Find Value");
    }
}
