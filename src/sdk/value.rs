//! Types et codes de `scssdk_value.h` (SDK SCS 1.17).

use super::base::ScsU32;

/// Type `scs_value_type_t` défini par `scssdk_value.h`.
pub type ScsValueType = u32;
pub const SCS_VALUE_TYPE_INVALID: ScsValueType = 0;
pub const SCS_VALUE_TYPE_BOOL: ScsValueType = 1;
pub const SCS_VALUE_TYPE_S32: ScsValueType = 2;
pub const SCS_VALUE_TYPE_U32: ScsValueType = 3;
pub const SCS_VALUE_TYPE_U64: ScsValueType = 4;
pub const SCS_VALUE_TYPE_FLOAT: ScsValueType = 5;
pub const SCS_VALUE_TYPE_DOUBLE: ScsValueType = 6;
pub const SCS_VALUE_TYPE_FVECTOR: ScsValueType = 7;
pub const SCS_VALUE_TYPE_DVECTOR: ScsValueType = 8;
pub const SCS_VALUE_TYPE_EULER: ScsValueType = 9;
pub const SCS_VALUE_TYPE_FPLACEMENT: ScsValueType = 10;
pub const SCS_VALUE_TYPE_DPLACEMENT: ScsValueType = 11;
pub const SCS_VALUE_TYPE_STRING: ScsValueType = 12;
pub const SCS_VALUE_TYPE_S64: ScsValueType = 13;
pub const SCS_VALUE_TYPE_LAST: ScsValueType = SCS_VALUE_TYPE_S64;

/// Représentation compatible avec `scs_value_t` de `scssdk_value.h`.
/// La structure C contient un `union` de 40 octets après les deux champs u32.
/// Le tampon privé réserve exactement cette place sans exposer une union Rust
/// non sûre; la taille totale est donc les 48 octets vérifiés par l'en-tête.
#[repr(C, align(8))]
pub struct ScsValue {
    pub value_type: ScsValueType,
    pub _padding: ScsU32,
    value: [u8; 40],
}

impl ScsValue {
    /// Lit le premier membre float de l'union, tel que documenté pour
    /// `SCS_VALUE_TYPE_FLOAT` dans `scssdk_value.h`.
    #[inline]
    pub fn as_f32(&self) -> f32 {
        f32::from_ne_bytes([self.value[0], self.value[1], self.value[2], self.value[3]])
    }
}

// Vérification à la compilation de la taille imposée par scssdk_value.h.
const _: [(); 48] = [(); core::mem::size_of::<ScsValue>()];
