// Copyright (C) 2026 the Kelvaroq contributors.
// SPDX-License-Identifier: GPL-3.0-or-later

pub mod bvh;
pub mod dxbc;
pub mod dxil;
pub mod emit;
pub mod gfx10;
pub mod io;
pub mod ir;
pub mod native;
pub mod shadow_atlas;
pub mod resource;
pub mod spill;
pub mod structure;
pub mod wave_skip;
pub mod wide_tiles;

pub use dxbc::{Container, FourCC, Part};
pub use dxil::{DxilProgram, ShaderKind, XboxExtras};
pub use native::{
    HwStage, NativeProgram, ResourceType, RootParam, RootType, UsedResource, native_programs,
};

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ShaderError {
    #[error("not a DXBC container")]
    NotDxbc,
    #[error("malformed shader: {0}")]
    Malformed(&'static str),
    #[error("GFX10 code at {offset:#x}: {reason}")]
    Isa { offset: usize, reason: &'static str },
    #[error("GFX10 code at {offset:#x}: {what} is not supported")]
    Unsupported { offset: usize, what: &'static str },
}

pub fn sources() -> &'static [u8; 32] {
    const SOURCES: [u8; 32] = include!(concat!(env!("OUT_DIR"), "/sources.rs"));
    &SOURCES
}

pub const SWITCHES: &[&str] = &[
    "OCEANBAY_BUFSIZE_HANDLE",
    "OCEANBAY_DIRECT_BINDINGS",
    "OCEANBAY_DECAL_FINITE_MATH",
    "OCEANBAY_EXACT",
    "OCEANBAY_EXECZ_WAVE_SKIP",
    "OCEANBAY_FIRSTLANE_OWN",
    "OCEANBAY_FP32_DENORM",
    "OCEANBAY_GROUP_LIMIT",
    "OCEANBAY_HANDLE_INDEX_KIND",
    "OCEANBAY_INTERP_HALVES",
    "OCEANBAY_INTERP_ROWS",
    "OCEANBAY_JOIN_EDGES",
    "OCEANBAY_KILL_EXITS",
    "OCEANBAY_LDS_BOUNDS",
    "OCEANBAY_LDS_LOCKSTEP",
    "OCEANBAY_LDS_NEGATED_ADD_CAS",
    "OCEANBAY_LOOP_CAPS",
    "OCEANBAY_LOOP_EXIT",
    "OCEANBAY_LOOP_REPORT",
    "OCEANBAY_MAD64_WORDS",
    "OCEANBAY_MESH_EARLY_OUTPUTS",
    "OCEANBAY_MESH_EDGE_FLAGS",
    "OCEANBAY_MESH_EXACT_COUNTS",
    "OCEANBAY_MIN_MAX_FORMS",
    "OCEANBAY_PAIRS_BALLOT_REGION",
    "OCEANBAY_PAIRS_LDS_SYNC",
    "OCEANBAY_POINT_ROUND",
    "OCEANBAY_RQ_BRANCH",
    "OCEANBAY_RQ_TMIN",
    "OCEANBAY_SCALAR_WAVE",
    "OCEANBAY_SCALAR_WAVE_PIXEL",
    "OCEANBAY_SELECT_MASK_LANES",
    "OCEANBAY_SHADER_FLOW",
    "OCEANBAY_SHADER_GUARDED_VALUES",
    "OCEANBAY_SHADER_HEAP_SIGN",
    "OCEANBAY_SHADER_LOOP_LIMIT",
    "OCEANBAY_SHADER_NATIVE_FLOAT",
    "OCEANBAY_SHADER_CONSTANT_FLOAT",
    "OCEANBAY_SHADER_OPT",
    "OCEANBAY_SHADER_TABLE_BASE",
    "OCEANBAY_SHADER_WIDE_READS",
    "OCEANBAY_SHADOW_TILED_FORM",
    "OCEANBAY_SLOT_ADDRESSES",
    "OCEANBAY_SSR_PREPASS_FORM",
    "OCEANBAY_THREAD_TICKET",
    "OCEANBAY_TILE_LDS_FORM",
    "OCEANBAY_UNIFORM_HEAP",
    "OCEANBAY_USER_DATA_DYNAMIC_ROW",
    "OCEANBAY_WAVE32_LANE_NUMBER",
    "OCEANBAY_WAVE64_PAIRED",
    "OCEANBAY_WAVE_LOCAL",
    "OCEANBAY_WAVE_ZERO_MASK",
    "OCEANBAY_WIDE_BARRIER_GUARD",
    "OCEANBAY_ZERO_STRIDE_NULL",
];
