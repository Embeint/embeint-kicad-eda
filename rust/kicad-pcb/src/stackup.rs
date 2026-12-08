// SPDX-License-Identifier: GPL-3.0-or-later
//! The pinned stackup palette and row header bodies. No panel or board state is fabricated.
extern crate alloc;
use alloc::{format, vec::Vec};
use kicad_gal::color4d::Color4D;
use kicad_kiplatform_wxgtk::host::Colour;
use kicad_map_helpers::WxString;

pub const UNIT: &str = "pcbnew.board_stackup_manager.application.ui.p003";
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Undefined(&'static str),
    Alloc,
    Unported {
        unit: &'static str,
        upstream: &'static str,
    },
}
pub type Result<T> = core::result::Result<T, Error>;
/// The unfixed C++ enum admits values 0..7, including the two unnamed values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoardStackupItemType(u8);
impl BoardStackupItemType {
    pub const UNDEFINED: Self = Self(0);
    pub const COPPER: Self = Self(1);
    pub const DIELECTRIC: Self = Self(2);
    pub const SOLDERPASTE: Self = Self(3);
    pub const SOLDERMASK: Self = Self(4);
    pub const SILKSCREEN: Self = Self(5);
    pub fn from_native(value: u8) -> Result<Self> {
        if value > 7 {
            return Err(Error::Undefined("undefined stackup enum conversion"));
        }
        Ok(Self(value))
    }
}
pub fn text(value: &str) -> Result<WxString> {
    let mut units = Vec::new();
    units.try_reserve(value.len()).map_err(|_| Error::Alloc)?;
    units.extend(value.chars().map(|c| c as i32));
    WxString::from_units(&units).map_err(|_| Error::Alloc)
}
/// wx calls remain at their real operation boundaries. Catalog literals use _HKI,
/// which marks text without translating it. Only GetStandardCopperFinishes(true)
/// invokes the translator, once per finish in source order.
pub trait PaletteHost {
    fn translate(&mut self, value: &WxString) -> Result<WxString>;
    fn cmp_no_case(&mut self, left: &WxString, right: &WxString) -> Result<bool>;
}
pub fn not_specified_prm() -> Result<WxString> {
    text("Not specified")
}
pub fn is_color_name_normalized(name: &WxString, host: &mut dyn PaletteHost) -> Result<bool> {
    for candidate in ["Green", "Red", "Blue", "Black", "White", "Yellow"] {
        if host.cmp_no_case(&text(candidate)?, name)? {
            return Ok(true);
        }
    }
    Ok(false)
}
#[derive(Debug)]
pub struct FabLayerColor {
    name: WxString,
    color: Color4D,
}
impl Default for FabLayerColor {
    fn default() -> Self {
        Self {
            name: WxString::new(),
            color: Color4D::new(),
        }
    }
}
impl FabLayerColor {
    pub fn new(name: &WxString, color: &Colour) -> Result<Self> {
        Ok(Self {
            name: name.try_clone().map_err(|_| Error::Alloc)?,
            color: Color4D::from_wx_colour(color),
        })
    }
    pub fn get_name(&self) -> &WxString {
        &self.name
    }
    pub fn get_color(&self, kind: BoardStackupItemType) -> Result<Color4D> {
        // Private color state comes only from wxColour or the default constructor,
        // so COLOR4D's component assertions cannot fire in this class's domain.
        self.color
            .with_alpha(if kind == BoardStackupItemType::SOLDERMASK {
                0.83
            } else {
                1.0
            })
            .map_err(|_| Error::Undefined("invalid private color state"))
    }
    pub fn get_color_as_string(&self, host: &mut dyn PaletteHost) -> Result<WxString> {
        if is_color_name_normalized(&self.name, host)? {
            return self.name.try_clone().map_err(|_| Error::Alloc);
        }
        text(&format!(
            "R{}G{}B{}",
            (self.color.r * 255.0) as i32,
            (self.color.g * 255.0) as i32,
            (self.color.b * 255.0) as i32
        ))
    }
}
pub fn get_standard_copper_finishes(
    translate: bool,
    host: &mut dyn PaletteHost,
) -> Result<Vec<WxString>> {
    let mut out = Vec::new();
    out.try_reserve(14).map_err(|_| Error::Alloc)?;
    for name in [
        "Not specified",
        "ENIG",
        "ENEPIG",
        "HAL SnPb",
        "HAL lead-free",
        "Hard gold",
        "Immersion tin",
        "Immersion nickel",
        "Immersion silver",
        "Immersion gold",
        "HT_OSP",
        "OSP",
        "None",
        "User defined",
    ] {
        let name = text(name)?;
        out.push(if translate {
            host.translate(&name)?
        } else {
            name
        });
    }
    Ok(out)
}
type Entry = (&'static str, [u8; 4]);
const JOB_COLORS: &[Entry] = &[
    ("Not specified", [80, 80, 80, 255]),
    ("Green", [60, 150, 80, 255]),
    ("Red", [128, 0, 0, 255]),
    ("Blue", [0, 0, 128, 255]),
    ("Purple", [80, 0, 80, 255]),
    ("Black", [20, 20, 20, 255]),
    ("White", [200, 200, 200, 255]),
    ("Yellow", [128, 128, 0, 255]),
    ("User defined", [128, 128, 128, 255]),
];
const DIELECTRIC_COLORS: &[Entry] = &[
    ("Not specified", [80, 80, 80, 255]),
    ("FR4 natural", [109, 116, 75, 212]),
    ("PTFE natural", [252, 252, 250, 230]),
    ("Polyimide", [205, 130, 0, 170]),
    ("Phenolic natural", [92, 17, 6, 230]),
    ("Aluminum", [213, 213, 213, 255]),
    ("User defined", [128, 128, 128, 212]),
];
fn color(entry: &Entry) -> Result<FabLayerColor> {
    let [red, green, blue, alpha] = entry.1;
    FabLayerColor::new(
        &text(entry.0)?,
        &Colour {
            red,
            green,
            blue,
            alpha,
        },
    )
}
/// Request-owned storage for the source's immutable global vectors. The returned
/// vector/name references keep identity: mask and silk share one vector, every
/// unsupported kind shares the same empty vector, and dielectric has its own.
pub struct StackupPalettes {
    job: Vec<FabLayerColor>,
    dielectric: Vec<FabLayerColor>,
    dummy: Vec<FabLayerColor>,
}
impl StackupPalettes {
    pub fn new() -> Result<Self> {
        fn list(entries: &[Entry]) -> Result<Vec<FabLayerColor>> {
            let mut out = Vec::new();
            out.try_reserve(entries.len()).map_err(|_| Error::Alloc)?;
            for entry in entries {
                out.push(color(entry)?);
            }
            Ok(out)
        }
        Ok(Self {
            job: list(JOB_COLORS)?,
            dielectric: list(DIELECTRIC_COLORS)?,
            dummy: Vec::new(),
        })
    }
    pub fn get_standard_colors(&self, kind: BoardStackupItemType) -> &Vec<FabLayerColor> {
        match kind {
            BoardStackupItemType::SILKSCREEN | BoardStackupItemType::SOLDERMASK => &self.job,
            BoardStackupItemType::DIELECTRIC => &self.dielectric,
            _ => &self.dummy,
        }
    }
    pub fn get_color_user_defined_list_idx(&self, kind: BoardStackupItemType) -> i32 {
        // size_t(0)-1 narrows to -1 on the target. All actual lists have <=9 entries.
        self.get_standard_colors(kind).len() as i32 - 1
    }
    fn at(&self, kind: BoardStackupItemType, index: i32) -> Result<&FabLayerColor> {
        usize::try_from(index)
            .ok()
            .and_then(|i| self.get_standard_colors(kind).get(i))
            .ok_or(Error::Undefined("stackup color index out of bounds"))
    }
    pub fn get_standard_color(&self, kind: BoardStackupItemType, index: i32) -> Result<Color4D> {
        self.at(kind, index)?.get_color(kind)
    }
    pub fn get_standard_color_name(
        &self,
        kind: BoardStackupItemType,
        index: i32,
    ) -> Result<&WxString> {
        Ok(self.at(kind, index)?.get_name())
    }
    pub fn get_default_user_color(&self, kind: BoardStackupItemType) -> Result<Color4D> {
        self.get_standard_color(kind, self.get_color_user_defined_list_idx(kind))
    }
    pub fn is_custom_color_idx(&self, kind: BoardStackupItemType, index: i32) -> bool {
        index == self.get_color_user_defined_list_idx(kind)
    }
}
/// The row constructor stores a nullable item identity without dereferencing it.
/// Control handles belong to the host; construction initializes all 13 to null.
pub struct BoardStackupRowUiItem<'a, I, C> {
    pub item: Option<&'a I>,
    pub sub_item: i32,
    pub row: i32,
    pub enabled: bool,
    pub controls: [Option<&'a C>; 13],
    pub user_color: Color4D,
}
impl<'a, I, C> BoardStackupRowUiItem<'a, I, C> {
    pub fn new(item: Option<&'a I>, sub_item: i32, row: i32) -> Self {
        Self {
            item,
            sub_item,
            row,
            enabled: false,
            controls: [None; 13],
            user_color: Color4D::new(),
        }
    }
}
/// A future source-created panel owns its stackup S. No public constructor accepts
/// invented private panel state. GetStackup's continuation is the real borrowed field.
pub struct PanelSetupBoardStackup<S> {
    stackup: S,
}
impl<S> PanelSetupBoardStackup<S> {
    pub fn new() -> Result<Self> {
        // UNPORTED(pcbnew.board_stackup_manager.application.ui.p002): PANEL_SETUP_BOARD_STACKUP::PANEL_SETUP_BOARD_STACKUP
        Err(Error::Unported {
            unit: "pcbnew.board_stackup_manager.application.ui.p002",
            upstream: "PANEL_SETUP_BOARD_STACKUP::PANEL_SETUP_BOARD_STACKUP",
        })
    }
    pub fn get_stackup(&self) -> &S {
        &self.stackup
    }
}
