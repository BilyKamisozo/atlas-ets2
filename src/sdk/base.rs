//! Types et codes de `scssdk.h` (SDK SCS 1.17).

// *** Codes de résultat ***

pub type ScsResult = i32; // typedef scs_s32_t scs_result_t (s32 => signé 32 bits)
pub const SCS_RESULT_OK: ScsResult = 0;
pub const SCS_RESULT_UNSUPPORTED: ScsResult = -1;
pub const SCS_RESULT_INVALID_PARAMETER: ScsResult = -2;
pub const SCS_RESULT_ALREADY_REGISTERED: ScsResult = -3;
pub const SCS_RESULT_NOT_FOUND: ScsResult = -4;
pub const SCS_RESULT_UNSUPPORTED_TYPE: ScsResult = -5;
pub const SCS_RESULT_NOT_NOW: ScsResult = -6;
pub const SCS_RESULT_GENERIC_ERROR: ScsResult = -7;

// *** Types à taille fixe ***
pub type ScsU32 = u32;

// #define SCS_U32_NIL (static_cast<scs_u32_t>(-1))
pub const SCS_U32_NIL: ScsU32 = u32::MAX;

// scssdk_telemetry.h ligne 26 : SCS_TELEMETRY_VERSION_1_00 = SCS_MAKE_VERSION(1, 0)
// scssdk.h ligne 134 : SCS_MAKE_VERSION(major, minor) = ((major << 16) | minor)
// => (1 << 16) | 0 = 0x0001_0000
pub const fn scs_make_version(major: u32, minor: u32) -> ScsU32 {
    (major << 16) | minor
}
pub const SCS_TELEMETRY_VERSION_1_00: ScsU32 = scs_make_version(1, 0);
