//! `scssdk_value.h` (SDK SCS 1.17).
//!
//! (@brief) Structures representing varying type values in the SDK.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case)]

use crate::scssdk::*;


pub type scs_value_type_t = scs_u32_t;
pub const SCS_VALUE_TYPE_INVALID: scs_value_type_t = 0;
pub const SCS_VALUE_TYPE_bool: scs_value_type_t = 1;
pub const SCS_VALUE_TYPE_s32: scs_value_type_t = 2;
pub const SCS_VALUE_TYPE_u32: scs_value_type_t = 3;
pub const SCS_VALUE_TYPE_u64: scs_value_type_t = 4;
pub const SCS_VALUE_TYPE_float: scs_value_type_t = 5;
pub const SCS_VALUE_TYPE_double: scs_value_type_t = 6;
pub const SCS_VALUE_TYPE_fvector: scs_value_type_t = 7;
pub const SCS_VALUE_TYPE_dvector: scs_value_type_t = 8;
pub const SCS_VALUE_TYPE_euler: scs_value_type_t = 9;
pub const SCS_VALUE_TYPE_fplacement: scs_value_type_t = 10;
pub const SCS_VALUE_TYPE_dplacement: scs_value_type_t = 11;
pub const SCS_VALUE_TYPE_string: scs_value_type_t = 12;
pub const SCS_VALUE_TYPE_s64: scs_value_type_t = 13;
pub const SCS_VALUE_TYPE_LAST: scs_value_type_t = SCS_VALUE_TYPE_s64;


/**
 *(@name) Simple data types.
 */
//@{
#[repr(C)]
#[derive(Clone, Copy)]
pub struct scs_value_bool_t {
    pub value: scs_u8_t //< Nonzero value is true, zero false.
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct scs_value_s32_t {
    pub value: scs_s32_t
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct scs_value_u32_t {
    pub value: scs_u32_t
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct scs_value_u64_t {
    pub value: scs_u64_t
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct scs_value_s64_t {
    pub value: scs_s64_t
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct scs_value_float_t {
    pub value: scs_float_t
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct scs_value_double_t {
    pub value: scs_double_t
}
//@}

/**
 * @brief String value.
 *
 * The provided value is UTF8 encoded however in some documented
 * cases only limited ASCII compatible subset might be present.
 *
 * The pointer is never NULL.
 */
#[repr(C)]
#[derive(Clone, Copy)]
pub struct scs_value_string_t {
    pub value: scs_string_t
}

/**
 * @name Vector types.
 *
 * In local space the X points to right, Y up and Z backwards.
 * In world space the X points to east, Y up and Z south.
 */
//@{
#[repr(C)]
#[derive(Clone, Copy)]
pub struct scs_value_fvector_t {
    pub x: scs_float_t,
    pub y: scs_float_t,
    pub z: scs_float_t
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct scs_value_dvector_t {
    pub x: scs_double_t,
    pub y: scs_double_t,
    pub z: scs_double_t
}
//@}

/**
 * @brief Orientation of object.
 */
#[repr(C)]
#[derive(Clone, Copy)]
pub struct scs_value_euler_t {
    /**
     * @brief Heading.
     *
     * Stored in unit range where <0,1) corresponds to <0,360).
     *
     * The angle is measured counterclockwise in horizontal plane when looking
     * from top where 0 corresponds to forward (north), 0.25 to left (west),
     * 0.5 to backward (south) and 0.75 to right (east).
     */
    pub heading: scs_float_t,

    /**
     * @brief Pitch
     *
     * Stored in unit range where <-0.25,0.25> corresponds to <-90,90>.
     *
     * The pitch angle is zero when in horizontal direction,
     * with positive values pointing up (0.25 directly to zenith),
     * and negative values pointing down (-0.25 directly to nadir).
     */
    pub pitch: scs_float_t,

    /**
     * @brief Roll
     *
     * Stored in unit range where <-0.5,0.5> corresponds to <-180,180>.
     *
     * The angle is measured in counterclockwise when looking in direction of
     * the roll axis.
     */
    pub roll: scs_float_t
}

/**
 * @name Combination of position and orientation.
 */
//@{
#[repr(C)]
#[derive(Clone, Copy)]
pub struct scs_value_fplacement_t {
    pub position: scs_value_fvector_t,
    pub orientation: scs_value_euler_t
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct scs_value_dplacement_t {
    pub position: scs_value_dvector_t,
    pub orientation: scs_value_euler_t,
    pub _padding: scs_u32_t // Explicit padding.
}
//@}

/**
 * @brief Varying type storage for values.
 */
#[repr(C)]
#[derive(Clone, Copy)]
pub struct scs_value_t{
    /**
     * @brief Type of the value.
     */
    pub type_: scs_value_type_t,

    /**
     * @brief Explicit alignment for the union.
     */
    pub _padding: scs_u32_t,

    /**
     * @brief Storage.
     */
    pub union: scs_value_union_t
}
#[repr(C)]
#[derive(Clone, Copy)]
pub union scs_value_union_t {
    pub value_bool: scs_value_bool_t,
    pub value_s32: scs_value_s32_t,
    pub value_u32: scs_value_u32_t,
    pub value_u64: scs_value_u64_t,
    pub value_s64: scs_value_s64_t,
    pub value_float: scs_value_float_t,
    pub value_double: scs_value_double_t,
    pub value_fvector: scs_value_fvector_t,
    pub value_dvector: scs_value_dvector_t,
    pub value_euler: scs_value_euler_t,
    pub value_fplacement: scs_value_fplacement_t,
    pub value_dplacement: scs_value_dplacement_t,
    pub value_string: scs_value_string_t
}
scs_check_size!(scs_value_s32_t, 4, 4);
scs_check_size!(scs_value_u32_t, 4, 4);
scs_check_size!(scs_value_u64_t, 8, 8);
scs_check_size!(scs_value_s64_t, 8, 8);
scs_check_size!(scs_value_float_t, 4, 4);
scs_check_size!(scs_value_double_t, 8, 8);
scs_check_size!(scs_value_fvector_t, 12, 12);
scs_check_size!(scs_value_dvector_t, 24, 24);
scs_check_size!(scs_value_fplacement_t, 24, 24);
scs_check_size!(scs_value_dplacement_t, 40, 40);
scs_check_size!(scs_value_string_t, 4, 8);
scs_check_size!(scs_value_t, 48, 48);

/**
 * @brief Combination of value and its name.
 */
#[repr(C)]
#[derive(Clone, Copy)]
pub struct scs_name_value_t {
    /**
     * @brief Name of this value.
     *
     * ASCII subset of UTF-8.
     */
    pub name: scs_string_t,

    /**
     * @brief Zero-based index of the value for array-like values.
     *
     * For non-array values it is set to SCS_U32_NIL.
     */
    pub index: scs_u32_t,

    /**
     * @brief Explicit 8-byte alignment for the value part.
     */
    #[cfg(target_pointer_width = "64")]
    pub _padding: scs_u32_t,

    /**
     * @brief The value itself.
     */
    pub value: scs_value_t
}
scs_check_size!(scs_name_value_t, 56, 64);
