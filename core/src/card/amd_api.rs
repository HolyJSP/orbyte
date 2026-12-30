//! Made by bindgen from AMD's AMF headers 1.5.3. Don't edit by hand.
//
// Notice Regarding Standards.  AMD does not provide a license or sublicense to
// any Intellectual Property Rights relating to any standards, including but not
// limited to any audio and/or video codec technologies such as MPEG-2, MPEG-4;
// AVC/H.264; HEVC/H.265; AAC decode/FFMPEG; AAC encode/FFMPEG; VC-1; and MP3
// (collectively, the "Media Technologies"). For clarity, you will pay any
// royalties due for such third party technologies, which may include the Media
// Technologies that are owed as a result of AMD providing the Software to you.
//
// MIT license
//
// Copyright (c) 2018 Advanced Micro Devices, Inc. All rights reserved.
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in
// all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
// THE SOFTWARE.
//
#![allow(warnings, clippy::all)]

pub type __gnuc_va_list = __builtin_va_list;
pub type va_list = __gnuc_va_list;
pub type wchar_t = ::std::os::raw::c_ushort;
pub type amf_int64 = i64;
pub type amf_int32 = i32;
pub type amf_uint64 = u64;
pub type amf_uint32 = u32;
pub type amf_uint16 = u16;
pub type amf_uint8 = u8;
pub type amf_size = usize;
pub type amf_handle = *mut ::std::os::raw::c_void;
pub type amf_double = f64;
pub type amf_float = f32;
pub type amf_bool = amf_uint8;
pub type amf_long = i32;
pub type amf_int = ::std::os::raw::c_int;
pub type amf_uint = ::std::os::raw::c_uint;
pub type amf_pts = amf_int64;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFRect {
    pub left: amf_int32,
    pub top: amf_int32,
    pub right: amf_int32,
    pub bottom: amf_int32,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFRect"][::std::mem::size_of::<AMFRect>() - 16usize];
    ["Alignment of AMFRect"][::std::mem::align_of::<AMFRect>() - 4usize];
    ["Offset of field: AMFRect::left"][::std::mem::offset_of!(AMFRect, left) - 0usize];
    ["Offset of field: AMFRect::top"][::std::mem::offset_of!(AMFRect, top) - 4usize];
    ["Offset of field: AMFRect::right"][::std::mem::offset_of!(AMFRect, right) - 8usize];
    ["Offset of field: AMFRect::bottom"][::std::mem::offset_of!(AMFRect, bottom) - 12usize];
};
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFSize {
    pub width: amf_int32,
    pub height: amf_int32,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFSize"][::std::mem::size_of::<AMFSize>() - 8usize];
    ["Alignment of AMFSize"][::std::mem::align_of::<AMFSize>() - 4usize];
    ["Offset of field: AMFSize::width"][::std::mem::offset_of!(AMFSize, width) - 0usize];
    ["Offset of field: AMFSize::height"][::std::mem::offset_of!(AMFSize, height) - 4usize];
};
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFPoint {
    pub x: amf_int32,
    pub y: amf_int32,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFPoint"][::std::mem::size_of::<AMFPoint>() - 8usize];
    ["Alignment of AMFPoint"][::std::mem::align_of::<AMFPoint>() - 4usize];
    ["Offset of field: AMFPoint::x"][::std::mem::offset_of!(AMFPoint, x) - 0usize];
    ["Offset of field: AMFPoint::y"][::std::mem::offset_of!(AMFPoint, y) - 4usize];
};
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFFloatPoint2D {
    pub x: amf_float,
    pub y: amf_float,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFFloatPoint2D"][::std::mem::size_of::<AMFFloatPoint2D>() - 8usize];
    ["Alignment of AMFFloatPoint2D"][::std::mem::align_of::<AMFFloatPoint2D>() - 4usize];
    ["Offset of field: AMFFloatPoint2D::x"][::std::mem::offset_of!(AMFFloatPoint2D, x) - 0usize];
    ["Offset of field: AMFFloatPoint2D::y"][::std::mem::offset_of!(AMFFloatPoint2D, y) - 4usize];
};
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFFloatSize {
    pub width: amf_float,
    pub height: amf_float,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFFloatSize"][::std::mem::size_of::<AMFFloatSize>() - 8usize];
    ["Alignment of AMFFloatSize"][::std::mem::align_of::<AMFFloatSize>() - 4usize];
    ["Offset of field: AMFFloatSize::width"][::std::mem::offset_of!(AMFFloatSize, width) - 0usize];
    ["Offset of field: AMFFloatSize::height"]
        [::std::mem::offset_of!(AMFFloatSize, height) - 4usize];
};
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFFloatPoint3D {
    pub x: amf_float,
    pub y: amf_float,
    pub z: amf_float,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFFloatPoint3D"][::std::mem::size_of::<AMFFloatPoint3D>() - 12usize];
    ["Alignment of AMFFloatPoint3D"][::std::mem::align_of::<AMFFloatPoint3D>() - 4usize];
    ["Offset of field: AMFFloatPoint3D::x"][::std::mem::offset_of!(AMFFloatPoint3D, x) - 0usize];
    ["Offset of field: AMFFloatPoint3D::y"][::std::mem::offset_of!(AMFFloatPoint3D, y) - 4usize];
    ["Offset of field: AMFFloatPoint3D::z"][::std::mem::offset_of!(AMFFloatPoint3D, z) - 8usize];
};
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFFloatVector4D {
    pub x: amf_float,
    pub y: amf_float,
    pub z: amf_float,
    pub w: amf_float,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFFloatVector4D"][::std::mem::size_of::<AMFFloatVector4D>() - 16usize];
    ["Alignment of AMFFloatVector4D"][::std::mem::align_of::<AMFFloatVector4D>() - 4usize];
    ["Offset of field: AMFFloatVector4D::x"][::std::mem::offset_of!(AMFFloatVector4D, x) - 0usize];
    ["Offset of field: AMFFloatVector4D::y"][::std::mem::offset_of!(AMFFloatVector4D, y) - 4usize];
    ["Offset of field: AMFFloatVector4D::z"][::std::mem::offset_of!(AMFFloatVector4D, z) - 8usize];
    ["Offset of field: AMFFloatVector4D::w"][::std::mem::offset_of!(AMFFloatVector4D, w) - 12usize];
};
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFRate {
    pub num: amf_uint32,
    pub den: amf_uint32,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFRate"][::std::mem::size_of::<AMFRate>() - 8usize];
    ["Alignment of AMFRate"][::std::mem::align_of::<AMFRate>() - 4usize];
    ["Offset of field: AMFRate::num"][::std::mem::offset_of!(AMFRate, num) - 0usize];
    ["Offset of field: AMFRate::den"][::std::mem::offset_of!(AMFRate, den) - 4usize];
};
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFRatio {
    pub num: amf_uint32,
    pub den: amf_uint32,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFRatio"][::std::mem::size_of::<AMFRatio>() - 8usize];
    ["Alignment of AMFRatio"][::std::mem::align_of::<AMFRatio>() - 4usize];
    ["Offset of field: AMFRatio::num"][::std::mem::offset_of!(AMFRatio, num) - 0usize];
    ["Offset of field: AMFRatio::den"][::std::mem::offset_of!(AMFRatio, den) - 4usize];
};
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AMFColor {
    pub __bindgen_anon_1: AMFColor__bindgen_ty_1,
}
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub union AMFColor__bindgen_ty_1 {
    pub __bindgen_anon_1: AMFColor__bindgen_ty_1__bindgen_ty_1,
    pub rgba: amf_uint32,
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFColor__bindgen_ty_1__bindgen_ty_1 {
    pub r: amf_uint8,
    pub g: amf_uint8,
    pub b: amf_uint8,
    pub a: amf_uint8,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFColor__bindgen_ty_1__bindgen_ty_1"]
        [::std::mem::size_of::<AMFColor__bindgen_ty_1__bindgen_ty_1>() - 4usize];
    ["Alignment of AMFColor__bindgen_ty_1__bindgen_ty_1"]
        [::std::mem::align_of::<AMFColor__bindgen_ty_1__bindgen_ty_1>() - 1usize];
    ["Offset of field: AMFColor__bindgen_ty_1__bindgen_ty_1::r"]
        [::std::mem::offset_of!(AMFColor__bindgen_ty_1__bindgen_ty_1, r) - 0usize];
    ["Offset of field: AMFColor__bindgen_ty_1__bindgen_ty_1::g"]
        [::std::mem::offset_of!(AMFColor__bindgen_ty_1__bindgen_ty_1, g) - 1usize];
    ["Offset of field: AMFColor__bindgen_ty_1__bindgen_ty_1::b"]
        [::std::mem::offset_of!(AMFColor__bindgen_ty_1__bindgen_ty_1, b) - 2usize];
    ["Offset of field: AMFColor__bindgen_ty_1__bindgen_ty_1::a"]
        [::std::mem::offset_of!(AMFColor__bindgen_ty_1__bindgen_ty_1, a) - 3usize];
};
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFColor__bindgen_ty_1"][::std::mem::size_of::<AMFColor__bindgen_ty_1>() - 4usize];
    ["Alignment of AMFColor__bindgen_ty_1"]
        [::std::mem::align_of::<AMFColor__bindgen_ty_1>() - 1usize];
    ["Offset of field: AMFColor__bindgen_ty_1::rgba"]
        [::std::mem::offset_of!(AMFColor__bindgen_ty_1, rgba) - 0usize];
};
impl Default for AMFColor__bindgen_ty_1 {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFColor"][::std::mem::size_of::<AMFColor>() - 4usize];
    ["Alignment of AMFColor"][::std::mem::align_of::<AMFColor>() - 1usize];
};
impl Default for AMFColor {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFGuid {
    pub data1: amf_uint32,
    pub data2: amf_uint16,
    pub data3: amf_uint16,
    pub data41: amf_uint8,
    pub data42: amf_uint8,
    pub data43: amf_uint8,
    pub data44: amf_uint8,
    pub data45: amf_uint8,
    pub data46: amf_uint8,
    pub data47: amf_uint8,
    pub data48: amf_uint8,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFGuid"][::std::mem::size_of::<AMFGuid>() - 16usize];
    ["Alignment of AMFGuid"][::std::mem::align_of::<AMFGuid>() - 4usize];
    ["Offset of field: AMFGuid::data1"][::std::mem::offset_of!(AMFGuid, data1) - 0usize];
    ["Offset of field: AMFGuid::data2"][::std::mem::offset_of!(AMFGuid, data2) - 4usize];
    ["Offset of field: AMFGuid::data3"][::std::mem::offset_of!(AMFGuid, data3) - 6usize];
    ["Offset of field: AMFGuid::data41"][::std::mem::offset_of!(AMFGuid, data41) - 8usize];
    ["Offset of field: AMFGuid::data42"][::std::mem::offset_of!(AMFGuid, data42) - 9usize];
    ["Offset of field: AMFGuid::data43"][::std::mem::offset_of!(AMFGuid, data43) - 10usize];
    ["Offset of field: AMFGuid::data44"][::std::mem::offset_of!(AMFGuid, data44) - 11usize];
    ["Offset of field: AMFGuid::data45"][::std::mem::offset_of!(AMFGuid, data45) - 12usize];
    ["Offset of field: AMFGuid::data46"][::std::mem::offset_of!(AMFGuid, data46) - 13usize];
    ["Offset of field: AMFGuid::data47"][::std::mem::offset_of!(AMFGuid, data47) - 14usize];
    ["Offset of field: AMFGuid::data48"][::std::mem::offset_of!(AMFGuid, data48) - 15usize];
};
pub const AMF_OK: AMF_RESULT = 0;
pub const AMF_FAIL: AMF_RESULT = 1;
pub const AMF_UNEXPECTED: AMF_RESULT = 2;
pub const AMF_ACCESS_DENIED: AMF_RESULT = 3;
pub const AMF_INVALID_ARG: AMF_RESULT = 4;
pub const AMF_OUT_OF_RANGE: AMF_RESULT = 5;
pub const AMF_OUT_OF_MEMORY: AMF_RESULT = 6;
pub const AMF_INVALID_POINTER: AMF_RESULT = 7;
pub const AMF_NO_INTERFACE: AMF_RESULT = 8;
pub const AMF_NOT_IMPLEMENTED: AMF_RESULT = 9;
pub const AMF_NOT_SUPPORTED: AMF_RESULT = 10;
pub const AMF_NOT_FOUND: AMF_RESULT = 11;
pub const AMF_ALREADY_INITIALIZED: AMF_RESULT = 12;
pub const AMF_NOT_INITIALIZED: AMF_RESULT = 13;
pub const AMF_INVALID_FORMAT: AMF_RESULT = 14;
pub const AMF_WRONG_STATE: AMF_RESULT = 15;
pub const AMF_FILE_NOT_OPEN: AMF_RESULT = 16;
pub const AMF_NO_DEVICE: AMF_RESULT = 17;
pub const AMF_DIRECTX_FAILED: AMF_RESULT = 18;
pub const AMF_OPENCL_FAILED: AMF_RESULT = 19;
pub const AMF_GLX_FAILED: AMF_RESULT = 20;
pub const AMF_XV_FAILED: AMF_RESULT = 21;
pub const AMF_ALSA_FAILED: AMF_RESULT = 22;
pub const AMF_EOF: AMF_RESULT = 23;
pub const AMF_REPEAT: AMF_RESULT = 24;
pub const AMF_INPUT_FULL: AMF_RESULT = 25;
pub const AMF_RESOLUTION_CHANGED: AMF_RESULT = 26;
pub const AMF_RESOLUTION_UPDATED: AMF_RESULT = 27;
pub const AMF_INVALID_DATA_TYPE: AMF_RESULT = 28;
pub const AMF_INVALID_RESOLUTION: AMF_RESULT = 29;
pub const AMF_CODEC_NOT_SUPPORTED: AMF_RESULT = 30;
pub const AMF_SURFACE_FORMAT_NOT_SUPPORTED: AMF_RESULT = 31;
pub const AMF_SURFACE_MUST_BE_SHARED: AMF_RESULT = 32;
pub const AMF_DECODER_NOT_PRESENT: AMF_RESULT = 33;
pub const AMF_DECODER_SURFACE_ALLOCATION_FAILED: AMF_RESULT = 34;
pub const AMF_DECODER_NO_FREE_SURFACES: AMF_RESULT = 35;
pub const AMF_ENCODER_NOT_PRESENT: AMF_RESULT = 36;
pub const AMF_DEM_ERROR: AMF_RESULT = 37;
pub const AMF_DEM_PROPERTY_READONLY: AMF_RESULT = 38;
pub const AMF_DEM_REMOTE_DISPLAY_CREATE_FAILED: AMF_RESULT = 39;
pub const AMF_DEM_START_ENCODING_FAILED: AMF_RESULT = 40;
pub const AMF_DEM_QUERY_OUTPUT_FAILED: AMF_RESULT = 41;
pub const AMF_TAN_CLIPPING_WAS_REQUIRED: AMF_RESULT = 42;
pub const AMF_TAN_UNSUPPORTED_VERSION: AMF_RESULT = 43;
pub const AMF_NEED_MORE_INPUT: AMF_RESULT = 44;
pub const AMF_VULKAN_FAILED: AMF_RESULT = 45;
pub type AMF_RESULT = ::std::os::raw::c_uint;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFInterfaceVtbl {
    pub Acquire: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFInterface) -> amf_long>,
    pub Release: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFInterface) -> amf_long>,
    pub QueryInterface: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFInterface,
            interfaceID: *const AMFGuid,
            ppInterface: *mut *mut ::std::os::raw::c_void,
        ) -> AMF_RESULT,
    >,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFInterfaceVtbl"][::std::mem::size_of::<AMFInterfaceVtbl>() - 24usize];
    ["Alignment of AMFInterfaceVtbl"][::std::mem::align_of::<AMFInterfaceVtbl>() - 8usize];
    ["Offset of field: AMFInterfaceVtbl::Acquire"]
        [::std::mem::offset_of!(AMFInterfaceVtbl, Acquire) - 0usize];
    ["Offset of field: AMFInterfaceVtbl::Release"]
        [::std::mem::offset_of!(AMFInterfaceVtbl, Release) - 8usize];
    ["Offset of field: AMFInterfaceVtbl::QueryInterface"]
        [::std::mem::offset_of!(AMFInterfaceVtbl, QueryInterface) - 16usize];
};
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct AMFInterface {
    pub pVtbl: *const AMFInterfaceVtbl,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFInterface"][::std::mem::size_of::<AMFInterface>() - 8usize];
    ["Alignment of AMFInterface"][::std::mem::align_of::<AMFInterface>() - 8usize];
    ["Offset of field: AMFInterface::pVtbl"][::std::mem::offset_of!(AMFInterface, pVtbl) - 0usize];
};
impl Default for AMFInterface {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub const AMF_VARIANT_EMPTY: AMF_VARIANT_TYPE = 0;
pub const AMF_VARIANT_BOOL: AMF_VARIANT_TYPE = 1;
pub const AMF_VARIANT_INT64: AMF_VARIANT_TYPE = 2;
pub const AMF_VARIANT_DOUBLE: AMF_VARIANT_TYPE = 3;
pub const AMF_VARIANT_RECT: AMF_VARIANT_TYPE = 4;
pub const AMF_VARIANT_SIZE: AMF_VARIANT_TYPE = 5;
pub const AMF_VARIANT_POINT: AMF_VARIANT_TYPE = 6;
pub const AMF_VARIANT_RATE: AMF_VARIANT_TYPE = 7;
pub const AMF_VARIANT_RATIO: AMF_VARIANT_TYPE = 8;
pub const AMF_VARIANT_COLOR: AMF_VARIANT_TYPE = 9;
pub const AMF_VARIANT_STRING: AMF_VARIANT_TYPE = 10;
pub const AMF_VARIANT_WSTRING: AMF_VARIANT_TYPE = 11;
pub const AMF_VARIANT_INTERFACE: AMF_VARIANT_TYPE = 12;
pub const AMF_VARIANT_FLOAT: AMF_VARIANT_TYPE = 13;
pub const AMF_VARIANT_FLOAT_SIZE: AMF_VARIANT_TYPE = 14;
pub const AMF_VARIANT_FLOAT_POINT2D: AMF_VARIANT_TYPE = 15;
pub const AMF_VARIANT_FLOAT_POINT3D: AMF_VARIANT_TYPE = 16;
pub const AMF_VARIANT_FLOAT_VECTOR4D: AMF_VARIANT_TYPE = 17;
pub type AMF_VARIANT_TYPE = ::std::os::raw::c_uint;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AMFVariantStruct {
    pub type_: AMF_VARIANT_TYPE,
    pub __bindgen_anon_1: AMFVariantStruct__bindgen_ty_1,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union AMFVariantStruct__bindgen_ty_1 {
    pub boolValue: amf_bool,
    pub int64Value: amf_int64,
    pub doubleValue: amf_double,
    pub stringValue: *mut ::std::os::raw::c_char,
    pub wstringValue: *mut wchar_t,
    pub pInterface: *mut AMFInterface,
    pub rectValue: AMFRect,
    pub sizeValue: AMFSize,
    pub pointValue: AMFPoint,
    pub rateValue: AMFRate,
    pub ratioValue: AMFRatio,
    pub colorValue: AMFColor,
    pub floatValue: amf_float,
    pub floatSizeValue: AMFFloatSize,
    pub floatPoint2DValue: AMFFloatPoint2D,
    pub floatPoint3DValue: AMFFloatPoint3D,
    pub floatVector4DValue: AMFFloatVector4D,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFVariantStruct__bindgen_ty_1"]
        [::std::mem::size_of::<AMFVariantStruct__bindgen_ty_1>() - 16usize];
    ["Alignment of AMFVariantStruct__bindgen_ty_1"]
        [::std::mem::align_of::<AMFVariantStruct__bindgen_ty_1>() - 8usize];
    ["Offset of field: AMFVariantStruct__bindgen_ty_1::boolValue"]
        [::std::mem::offset_of!(AMFVariantStruct__bindgen_ty_1, boolValue) - 0usize];
    ["Offset of field: AMFVariantStruct__bindgen_ty_1::int64Value"]
        [::std::mem::offset_of!(AMFVariantStruct__bindgen_ty_1, int64Value) - 0usize];
    ["Offset of field: AMFVariantStruct__bindgen_ty_1::doubleValue"]
        [::std::mem::offset_of!(AMFVariantStruct__bindgen_ty_1, doubleValue) - 0usize];
    ["Offset of field: AMFVariantStruct__bindgen_ty_1::stringValue"]
        [::std::mem::offset_of!(AMFVariantStruct__bindgen_ty_1, stringValue) - 0usize];
    ["Offset of field: AMFVariantStruct__bindgen_ty_1::wstringValue"]
        [::std::mem::offset_of!(AMFVariantStruct__bindgen_ty_1, wstringValue) - 0usize];
    ["Offset of field: AMFVariantStruct__bindgen_ty_1::pInterface"]
        [::std::mem::offset_of!(AMFVariantStruct__bindgen_ty_1, pInterface) - 0usize];
    ["Offset of field: AMFVariantStruct__bindgen_ty_1::rectValue"]
        [::std::mem::offset_of!(AMFVariantStruct__bindgen_ty_1, rectValue) - 0usize];
    ["Offset of field: AMFVariantStruct__bindgen_ty_1::sizeValue"]
        [::std::mem::offset_of!(AMFVariantStruct__bindgen_ty_1, sizeValue) - 0usize];
    ["Offset of field: AMFVariantStruct__bindgen_ty_1::pointValue"]
        [::std::mem::offset_of!(AMFVariantStruct__bindgen_ty_1, pointValue) - 0usize];
    ["Offset of field: AMFVariantStruct__bindgen_ty_1::rateValue"]
        [::std::mem::offset_of!(AMFVariantStruct__bindgen_ty_1, rateValue) - 0usize];
    ["Offset of field: AMFVariantStruct__bindgen_ty_1::ratioValue"]
        [::std::mem::offset_of!(AMFVariantStruct__bindgen_ty_1, ratioValue) - 0usize];
    ["Offset of field: AMFVariantStruct__bindgen_ty_1::colorValue"]
        [::std::mem::offset_of!(AMFVariantStruct__bindgen_ty_1, colorValue) - 0usize];
    ["Offset of field: AMFVariantStruct__bindgen_ty_1::floatValue"]
        [::std::mem::offset_of!(AMFVariantStruct__bindgen_ty_1, floatValue) - 0usize];
    ["Offset of field: AMFVariantStruct__bindgen_ty_1::floatSizeValue"]
        [::std::mem::offset_of!(AMFVariantStruct__bindgen_ty_1, floatSizeValue) - 0usize];
    ["Offset of field: AMFVariantStruct__bindgen_ty_1::floatPoint2DValue"]
        [::std::mem::offset_of!(AMFVariantStruct__bindgen_ty_1, floatPoint2DValue) - 0usize];
    ["Offset of field: AMFVariantStruct__bindgen_ty_1::floatPoint3DValue"]
        [::std::mem::offset_of!(AMFVariantStruct__bindgen_ty_1, floatPoint3DValue) - 0usize];
    ["Offset of field: AMFVariantStruct__bindgen_ty_1::floatVector4DValue"]
        [::std::mem::offset_of!(AMFVariantStruct__bindgen_ty_1, floatVector4DValue) - 0usize];
};
impl Default for AMFVariantStruct__bindgen_ty_1 {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFVariantStruct"][::std::mem::size_of::<AMFVariantStruct>() - 24usize];
    ["Alignment of AMFVariantStruct"][::std::mem::align_of::<AMFVariantStruct>() - 8usize];
    ["Offset of field: AMFVariantStruct::type_"]
        [::std::mem::offset_of!(AMFVariantStruct, type_) - 0usize];
};
impl Default for AMFVariantStruct {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFPropertyStorageObserverVtbl {
    pub OnPropertyChanged: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFPropertyStorageObserver, name: *const wchar_t),
    >,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFPropertyStorageObserverVtbl"]
        [::std::mem::size_of::<AMFPropertyStorageObserverVtbl>() - 8usize];
    ["Alignment of AMFPropertyStorageObserverVtbl"]
        [::std::mem::align_of::<AMFPropertyStorageObserverVtbl>() - 8usize];
    ["Offset of field: AMFPropertyStorageObserverVtbl::OnPropertyChanged"]
        [::std::mem::offset_of!(AMFPropertyStorageObserverVtbl, OnPropertyChanged) - 0usize];
};
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct AMFPropertyStorageObserver {
    pub pVtbl: *const AMFPropertyStorageObserverVtbl,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFPropertyStorageObserver"]
        [::std::mem::size_of::<AMFPropertyStorageObserver>() - 8usize];
    ["Alignment of AMFPropertyStorageObserver"]
        [::std::mem::align_of::<AMFPropertyStorageObserver>() - 8usize];
    ["Offset of field: AMFPropertyStorageObserver::pVtbl"]
        [::std::mem::offset_of!(AMFPropertyStorageObserver, pVtbl) - 0usize];
};
impl Default for AMFPropertyStorageObserver {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFPropertyStorageVtbl {
    pub Acquire:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFPropertyStorage) -> amf_long>,
    pub Release:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFPropertyStorage) -> amf_long>,
    pub QueryInterface: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFPropertyStorage,
            interfaceID: *const AMFGuid,
            ppInterface: *mut *mut ::std::os::raw::c_void,
        ) -> AMF_RESULT,
    >,
    pub SetProperty: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFPropertyStorage,
            name: *const wchar_t,
            value: AMFVariantStruct,
        ) -> AMF_RESULT,
    >,
    pub GetProperty: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFPropertyStorage,
            name: *const wchar_t,
            pValue: *mut AMFVariantStruct,
        ) -> AMF_RESULT,
    >,
    pub HasProperty: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFPropertyStorage, name: *const wchar_t) -> amf_bool,
    >,
    pub GetPropertyCount:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFPropertyStorage) -> amf_size>,
    pub GetPropertyAt: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFPropertyStorage,
            index: amf_size,
            name: *mut wchar_t,
            nameSize: amf_size,
            pValue: *mut AMFVariantStruct,
        ) -> AMF_RESULT,
    >,
    pub Clear:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFPropertyStorage) -> AMF_RESULT>,
    pub AddTo: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFPropertyStorage,
            pDest: *mut AMFPropertyStorage,
            overwrite: amf_bool,
            deep: amf_bool,
        ) -> AMF_RESULT,
    >,
    pub CopyTo: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFPropertyStorage,
            pDest: *mut AMFPropertyStorage,
            deep: amf_bool,
        ) -> AMF_RESULT,
    >,
    pub AddObserver: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFPropertyStorage,
            pObserver: *mut AMFPropertyStorageObserver,
        ),
    >,
    pub RemoveObserver: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFPropertyStorage,
            pObserver: *mut AMFPropertyStorageObserver,
        ),
    >,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFPropertyStorageVtbl"][::std::mem::size_of::<AMFPropertyStorageVtbl>() - 104usize];
    ["Alignment of AMFPropertyStorageVtbl"]
        [::std::mem::align_of::<AMFPropertyStorageVtbl>() - 8usize];
    ["Offset of field: AMFPropertyStorageVtbl::Acquire"]
        [::std::mem::offset_of!(AMFPropertyStorageVtbl, Acquire) - 0usize];
    ["Offset of field: AMFPropertyStorageVtbl::Release"]
        [::std::mem::offset_of!(AMFPropertyStorageVtbl, Release) - 8usize];
    ["Offset of field: AMFPropertyStorageVtbl::QueryInterface"]
        [::std::mem::offset_of!(AMFPropertyStorageVtbl, QueryInterface) - 16usize];
    ["Offset of field: AMFPropertyStorageVtbl::SetProperty"]
        [::std::mem::offset_of!(AMFPropertyStorageVtbl, SetProperty) - 24usize];
    ["Offset of field: AMFPropertyStorageVtbl::GetProperty"]
        [::std::mem::offset_of!(AMFPropertyStorageVtbl, GetProperty) - 32usize];
    ["Offset of field: AMFPropertyStorageVtbl::HasProperty"]
        [::std::mem::offset_of!(AMFPropertyStorageVtbl, HasProperty) - 40usize];
    ["Offset of field: AMFPropertyStorageVtbl::GetPropertyCount"]
        [::std::mem::offset_of!(AMFPropertyStorageVtbl, GetPropertyCount) - 48usize];
    ["Offset of field: AMFPropertyStorageVtbl::GetPropertyAt"]
        [::std::mem::offset_of!(AMFPropertyStorageVtbl, GetPropertyAt) - 56usize];
    ["Offset of field: AMFPropertyStorageVtbl::Clear"]
        [::std::mem::offset_of!(AMFPropertyStorageVtbl, Clear) - 64usize];
    ["Offset of field: AMFPropertyStorageVtbl::AddTo"]
        [::std::mem::offset_of!(AMFPropertyStorageVtbl, AddTo) - 72usize];
    ["Offset of field: AMFPropertyStorageVtbl::CopyTo"]
        [::std::mem::offset_of!(AMFPropertyStorageVtbl, CopyTo) - 80usize];
    ["Offset of field: AMFPropertyStorageVtbl::AddObserver"]
        [::std::mem::offset_of!(AMFPropertyStorageVtbl, AddObserver) - 88usize];
    ["Offset of field: AMFPropertyStorageVtbl::RemoveObserver"]
        [::std::mem::offset_of!(AMFPropertyStorageVtbl, RemoveObserver) - 96usize];
};
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct AMFPropertyStorage {
    pub pVtbl: *const AMFPropertyStorageVtbl,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFPropertyStorage"][::std::mem::size_of::<AMFPropertyStorage>() - 8usize];
    ["Alignment of AMFPropertyStorage"][::std::mem::align_of::<AMFPropertyStorage>() - 8usize];
    ["Offset of field: AMFPropertyStorage::pVtbl"]
        [::std::mem::offset_of!(AMFPropertyStorage, pVtbl) - 0usize];
};
impl Default for AMFPropertyStorage {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub const AMF_DATA_BUFFER: AMF_DATA_TYPE = 0;
pub const AMF_DATA_SURFACE: AMF_DATA_TYPE = 1;
pub const AMF_DATA_AUDIO_BUFFER: AMF_DATA_TYPE = 2;
pub const AMF_DATA_USER: AMF_DATA_TYPE = 1000;
pub type AMF_DATA_TYPE = ::std::os::raw::c_uint;
pub const AMF_MEMORY_UNKNOWN: AMF_MEMORY_TYPE = 0;
pub const AMF_MEMORY_HOST: AMF_MEMORY_TYPE = 1;
pub const AMF_MEMORY_DX9: AMF_MEMORY_TYPE = 2;
pub const AMF_MEMORY_DX11: AMF_MEMORY_TYPE = 3;
pub const AMF_MEMORY_OPENCL: AMF_MEMORY_TYPE = 4;
pub const AMF_MEMORY_OPENGL: AMF_MEMORY_TYPE = 5;
pub const AMF_MEMORY_XV: AMF_MEMORY_TYPE = 6;
pub const AMF_MEMORY_GRALLOC: AMF_MEMORY_TYPE = 7;
pub const AMF_MEMORY_COMPUTE_FOR_DX9: AMF_MEMORY_TYPE = 8;
pub const AMF_MEMORY_COMPUTE_FOR_DX11: AMF_MEMORY_TYPE = 9;
pub const AMF_MEMORY_VULKAN: AMF_MEMORY_TYPE = 10;
pub const AMF_MEMORY_DX12: AMF_MEMORY_TYPE = 11;
pub const AMF_MEMORY_LAST: AMF_MEMORY_TYPE = 12;
pub type AMF_MEMORY_TYPE = ::std::os::raw::c_uint;
pub const AMF_DX9: AMF_DX_VERSION = 90;
pub const AMF_DX9_EX: AMF_DX_VERSION = 91;
pub const AMF_DX11_0: AMF_DX_VERSION = 110;
pub const AMF_DX11_1: AMF_DX_VERSION = 111;
pub const AMF_DX12: AMF_DX_VERSION = 120;
pub type AMF_DX_VERSION = ::std::os::raw::c_uint;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFDataVtbl {
    pub Acquire: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFData) -> amf_long>,
    pub Release: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFData) -> amf_long>,
    pub QueryInterface: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFData,
            interfaceID: *const AMFGuid,
            ppInterface: *mut *mut ::std::os::raw::c_void,
        ) -> AMF_RESULT,
    >,
    pub SetProperty: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFData,
            name: *const wchar_t,
            value: AMFVariantStruct,
        ) -> AMF_RESULT,
    >,
    pub GetProperty: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFData,
            name: *const wchar_t,
            pValue: *mut AMFVariantStruct,
        ) -> AMF_RESULT,
    >,
    pub HasProperty: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFData, name: *const wchar_t) -> amf_bool,
    >,
    pub GetPropertyCount:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFData) -> amf_size>,
    pub GetPropertyAt: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFData,
            index: amf_size,
            name: *mut wchar_t,
            nameSize: amf_size,
            pValue: *mut AMFVariantStruct,
        ) -> AMF_RESULT,
    >,
    pub Clear: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFData) -> AMF_RESULT>,
    pub AddTo: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFData,
            pDest: *mut AMFPropertyStorage,
            overwrite: amf_bool,
            deep: amf_bool,
        ) -> AMF_RESULT,
    >,
    pub CopyTo: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFData,
            pDest: *mut AMFPropertyStorage,
            deep: amf_bool,
        ) -> AMF_RESULT,
    >,
    pub AddObserver: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFData, pObserver: *mut AMFPropertyStorageObserver),
    >,
    pub RemoveObserver: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFData, pObserver: *mut AMFPropertyStorageObserver),
    >,
    pub GetMemoryType:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFData) -> AMF_MEMORY_TYPE>,
    pub Duplicate: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFData,
            type_: AMF_MEMORY_TYPE,
            ppData: *mut *mut AMFData,
        ) -> AMF_RESULT,
    >,
    pub Convert: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFData, type_: AMF_MEMORY_TYPE) -> AMF_RESULT,
    >,
    pub Interop: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFData, type_: AMF_MEMORY_TYPE) -> AMF_RESULT,
    >,
    pub GetDataType:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFData) -> AMF_DATA_TYPE>,
    pub IsReusable: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFData) -> amf_bool>,
    pub SetPts: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFData, pts: amf_pts)>,
    pub GetPts: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFData) -> amf_pts>,
    pub SetDuration:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFData, duration: amf_pts)>,
    pub GetDuration: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFData) -> amf_pts>,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFDataVtbl"][::std::mem::size_of::<AMFDataVtbl>() - 184usize];
    ["Alignment of AMFDataVtbl"][::std::mem::align_of::<AMFDataVtbl>() - 8usize];
    ["Offset of field: AMFDataVtbl::Acquire"]
        [::std::mem::offset_of!(AMFDataVtbl, Acquire) - 0usize];
    ["Offset of field: AMFDataVtbl::Release"]
        [::std::mem::offset_of!(AMFDataVtbl, Release) - 8usize];
    ["Offset of field: AMFDataVtbl::QueryInterface"]
        [::std::mem::offset_of!(AMFDataVtbl, QueryInterface) - 16usize];
    ["Offset of field: AMFDataVtbl::SetProperty"]
        [::std::mem::offset_of!(AMFDataVtbl, SetProperty) - 24usize];
    ["Offset of field: AMFDataVtbl::GetProperty"]
        [::std::mem::offset_of!(AMFDataVtbl, GetProperty) - 32usize];
    ["Offset of field: AMFDataVtbl::HasProperty"]
        [::std::mem::offset_of!(AMFDataVtbl, HasProperty) - 40usize];
    ["Offset of field: AMFDataVtbl::GetPropertyCount"]
        [::std::mem::offset_of!(AMFDataVtbl, GetPropertyCount) - 48usize];
    ["Offset of field: AMFDataVtbl::GetPropertyAt"]
        [::std::mem::offset_of!(AMFDataVtbl, GetPropertyAt) - 56usize];
    ["Offset of field: AMFDataVtbl::Clear"][::std::mem::offset_of!(AMFDataVtbl, Clear) - 64usize];
    ["Offset of field: AMFDataVtbl::AddTo"][::std::mem::offset_of!(AMFDataVtbl, AddTo) - 72usize];
    ["Offset of field: AMFDataVtbl::CopyTo"][::std::mem::offset_of!(AMFDataVtbl, CopyTo) - 80usize];
    ["Offset of field: AMFDataVtbl::AddObserver"]
        [::std::mem::offset_of!(AMFDataVtbl, AddObserver) - 88usize];
    ["Offset of field: AMFDataVtbl::RemoveObserver"]
        [::std::mem::offset_of!(AMFDataVtbl, RemoveObserver) - 96usize];
    ["Offset of field: AMFDataVtbl::GetMemoryType"]
        [::std::mem::offset_of!(AMFDataVtbl, GetMemoryType) - 104usize];
    ["Offset of field: AMFDataVtbl::Duplicate"]
        [::std::mem::offset_of!(AMFDataVtbl, Duplicate) - 112usize];
    ["Offset of field: AMFDataVtbl::Convert"]
        [::std::mem::offset_of!(AMFDataVtbl, Convert) - 120usize];
    ["Offset of field: AMFDataVtbl::Interop"]
        [::std::mem::offset_of!(AMFDataVtbl, Interop) - 128usize];
    ["Offset of field: AMFDataVtbl::GetDataType"]
        [::std::mem::offset_of!(AMFDataVtbl, GetDataType) - 136usize];
    ["Offset of field: AMFDataVtbl::IsReusable"]
        [::std::mem::offset_of!(AMFDataVtbl, IsReusable) - 144usize];
    ["Offset of field: AMFDataVtbl::SetPts"]
        [::std::mem::offset_of!(AMFDataVtbl, SetPts) - 152usize];
    ["Offset of field: AMFDataVtbl::GetPts"]
        [::std::mem::offset_of!(AMFDataVtbl, GetPts) - 160usize];
    ["Offset of field: AMFDataVtbl::SetDuration"]
        [::std::mem::offset_of!(AMFDataVtbl, SetDuration) - 168usize];
    ["Offset of field: AMFDataVtbl::GetDuration"]
        [::std::mem::offset_of!(AMFDataVtbl, GetDuration) - 176usize];
};
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct AMFData {
    pub pVtbl: *const AMFDataVtbl,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFData"][::std::mem::size_of::<AMFData>() - 8usize];
    ["Alignment of AMFData"][::std::mem::align_of::<AMFData>() - 8usize];
    ["Offset of field: AMFData::pVtbl"][::std::mem::offset_of!(AMFData, pVtbl) - 0usize];
};
impl Default for AMFData {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFBufferObserverVtbl {
    pub OnBufferDataRelease: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFBufferObserver, pBuffer: *mut AMFBuffer),
    >,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFBufferObserverVtbl"][::std::mem::size_of::<AMFBufferObserverVtbl>() - 8usize];
    ["Alignment of AMFBufferObserverVtbl"]
        [::std::mem::align_of::<AMFBufferObserverVtbl>() - 8usize];
    ["Offset of field: AMFBufferObserverVtbl::OnBufferDataRelease"]
        [::std::mem::offset_of!(AMFBufferObserverVtbl, OnBufferDataRelease) - 0usize];
};
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct AMFBufferObserver {
    pub pVtbl: *const AMFBufferObserverVtbl,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFBufferObserver"][::std::mem::size_of::<AMFBufferObserver>() - 8usize];
    ["Alignment of AMFBufferObserver"][::std::mem::align_of::<AMFBufferObserver>() - 8usize];
    ["Offset of field: AMFBufferObserver::pVtbl"]
        [::std::mem::offset_of!(AMFBufferObserver, pVtbl) - 0usize];
};
impl Default for AMFBufferObserver {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFBufferVtbl {
    pub Acquire: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFBuffer) -> amf_long>,
    pub Release: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFBuffer) -> amf_long>,
    pub QueryInterface: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFBuffer,
            interfaceID: *const AMFGuid,
            ppInterface: *mut *mut ::std::os::raw::c_void,
        ) -> AMF_RESULT,
    >,
    pub SetProperty: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFBuffer,
            name: *const wchar_t,
            value: AMFVariantStruct,
        ) -> AMF_RESULT,
    >,
    pub GetProperty: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFBuffer,
            name: *const wchar_t,
            pValue: *mut AMFVariantStruct,
        ) -> AMF_RESULT,
    >,
    pub HasProperty: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFBuffer, name: *const wchar_t) -> amf_bool,
    >,
    pub GetPropertyCount:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFBuffer) -> amf_size>,
    pub GetPropertyAt: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFBuffer,
            index: amf_size,
            name: *mut wchar_t,
            nameSize: amf_size,
            pValue: *mut AMFVariantStruct,
        ) -> AMF_RESULT,
    >,
    pub Clear: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFBuffer) -> AMF_RESULT>,
    pub AddTo: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFBuffer,
            pDest: *mut AMFPropertyStorage,
            overwrite: amf_bool,
            deep: amf_bool,
        ) -> AMF_RESULT,
    >,
    pub CopyTo: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFBuffer,
            pDest: *mut AMFPropertyStorage,
            deep: amf_bool,
        ) -> AMF_RESULT,
    >,
    pub AddObserver: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFBuffer, pObserver: *mut AMFPropertyStorageObserver),
    >,
    pub RemoveObserver: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFBuffer, pObserver: *mut AMFPropertyStorageObserver),
    >,
    pub GetMemoryType:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFBuffer) -> AMF_MEMORY_TYPE>,
    pub Duplicate: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFBuffer,
            type_: AMF_MEMORY_TYPE,
            ppData: *mut *mut AMFData,
        ) -> AMF_RESULT,
    >,
    pub Convert: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFBuffer, type_: AMF_MEMORY_TYPE) -> AMF_RESULT,
    >,
    pub Interop: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFBuffer, type_: AMF_MEMORY_TYPE) -> AMF_RESULT,
    >,
    pub GetDataType:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFBuffer) -> AMF_DATA_TYPE>,
    pub IsReusable: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFBuffer) -> amf_bool>,
    pub SetPts: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFBuffer, pts: amf_pts)>,
    pub GetPts: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFBuffer) -> amf_pts>,
    pub SetDuration:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFBuffer, duration: amf_pts)>,
    pub GetDuration: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFBuffer) -> amf_pts>,
    pub SetSize: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFBuffer, newSize: amf_size) -> AMF_RESULT,
    >,
    pub GetSize: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFBuffer) -> amf_size>,
    pub GetNative: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFBuffer) -> *mut ::std::os::raw::c_void,
    >,
    pub AddObserver_Buffer: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFBuffer, pObserver: *mut AMFBufferObserver),
    >,
    pub RemoveObserver_Buffer: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFBuffer, pObserver: *mut AMFBufferObserver),
    >,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFBufferVtbl"][::std::mem::size_of::<AMFBufferVtbl>() - 224usize];
    ["Alignment of AMFBufferVtbl"][::std::mem::align_of::<AMFBufferVtbl>() - 8usize];
    ["Offset of field: AMFBufferVtbl::Acquire"]
        [::std::mem::offset_of!(AMFBufferVtbl, Acquire) - 0usize];
    ["Offset of field: AMFBufferVtbl::Release"]
        [::std::mem::offset_of!(AMFBufferVtbl, Release) - 8usize];
    ["Offset of field: AMFBufferVtbl::QueryInterface"]
        [::std::mem::offset_of!(AMFBufferVtbl, QueryInterface) - 16usize];
    ["Offset of field: AMFBufferVtbl::SetProperty"]
        [::std::mem::offset_of!(AMFBufferVtbl, SetProperty) - 24usize];
    ["Offset of field: AMFBufferVtbl::GetProperty"]
        [::std::mem::offset_of!(AMFBufferVtbl, GetProperty) - 32usize];
    ["Offset of field: AMFBufferVtbl::HasProperty"]
        [::std::mem::offset_of!(AMFBufferVtbl, HasProperty) - 40usize];
    ["Offset of field: AMFBufferVtbl::GetPropertyCount"]
        [::std::mem::offset_of!(AMFBufferVtbl, GetPropertyCount) - 48usize];
    ["Offset of field: AMFBufferVtbl::GetPropertyAt"]
        [::std::mem::offset_of!(AMFBufferVtbl, GetPropertyAt) - 56usize];
    ["Offset of field: AMFBufferVtbl::Clear"]
        [::std::mem::offset_of!(AMFBufferVtbl, Clear) - 64usize];
    ["Offset of field: AMFBufferVtbl::AddTo"]
        [::std::mem::offset_of!(AMFBufferVtbl, AddTo) - 72usize];
    ["Offset of field: AMFBufferVtbl::CopyTo"]
        [::std::mem::offset_of!(AMFBufferVtbl, CopyTo) - 80usize];
    ["Offset of field: AMFBufferVtbl::AddObserver"]
        [::std::mem::offset_of!(AMFBufferVtbl, AddObserver) - 88usize];
    ["Offset of field: AMFBufferVtbl::RemoveObserver"]
        [::std::mem::offset_of!(AMFBufferVtbl, RemoveObserver) - 96usize];
    ["Offset of field: AMFBufferVtbl::GetMemoryType"]
        [::std::mem::offset_of!(AMFBufferVtbl, GetMemoryType) - 104usize];
    ["Offset of field: AMFBufferVtbl::Duplicate"]
        [::std::mem::offset_of!(AMFBufferVtbl, Duplicate) - 112usize];
    ["Offset of field: AMFBufferVtbl::Convert"]
        [::std::mem::offset_of!(AMFBufferVtbl, Convert) - 120usize];
    ["Offset of field: AMFBufferVtbl::Interop"]
        [::std::mem::offset_of!(AMFBufferVtbl, Interop) - 128usize];
    ["Offset of field: AMFBufferVtbl::GetDataType"]
        [::std::mem::offset_of!(AMFBufferVtbl, GetDataType) - 136usize];
    ["Offset of field: AMFBufferVtbl::IsReusable"]
        [::std::mem::offset_of!(AMFBufferVtbl, IsReusable) - 144usize];
    ["Offset of field: AMFBufferVtbl::SetPts"]
        [::std::mem::offset_of!(AMFBufferVtbl, SetPts) - 152usize];
    ["Offset of field: AMFBufferVtbl::GetPts"]
        [::std::mem::offset_of!(AMFBufferVtbl, GetPts) - 160usize];
    ["Offset of field: AMFBufferVtbl::SetDuration"]
        [::std::mem::offset_of!(AMFBufferVtbl, SetDuration) - 168usize];
    ["Offset of field: AMFBufferVtbl::GetDuration"]
        [::std::mem::offset_of!(AMFBufferVtbl, GetDuration) - 176usize];
    ["Offset of field: AMFBufferVtbl::SetSize"]
        [::std::mem::offset_of!(AMFBufferVtbl, SetSize) - 184usize];
    ["Offset of field: AMFBufferVtbl::GetSize"]
        [::std::mem::offset_of!(AMFBufferVtbl, GetSize) - 192usize];
    ["Offset of field: AMFBufferVtbl::GetNative"]
        [::std::mem::offset_of!(AMFBufferVtbl, GetNative) - 200usize];
    ["Offset of field: AMFBufferVtbl::AddObserver_Buffer"]
        [::std::mem::offset_of!(AMFBufferVtbl, AddObserver_Buffer) - 208usize];
    ["Offset of field: AMFBufferVtbl::RemoveObserver_Buffer"]
        [::std::mem::offset_of!(AMFBufferVtbl, RemoveObserver_Buffer) - 216usize];
};
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct AMFBuffer {
    pub pVtbl: *const AMFBufferVtbl,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFBuffer"][::std::mem::size_of::<AMFBuffer>() - 8usize];
    ["Alignment of AMFBuffer"][::std::mem::align_of::<AMFBuffer>() - 8usize];
    ["Offset of field: AMFBuffer::pVtbl"][::std::mem::offset_of!(AMFBuffer, pVtbl) - 0usize];
};
impl Default for AMFBuffer {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub const AMFAF_UNKNOWN: AMF_AUDIO_FORMAT = -1;
pub const AMFAF_U8: AMF_AUDIO_FORMAT = 0;
pub const AMFAF_S16: AMF_AUDIO_FORMAT = 1;
pub const AMFAF_S32: AMF_AUDIO_FORMAT = 2;
pub const AMFAF_FLT: AMF_AUDIO_FORMAT = 3;
pub const AMFAF_DBL: AMF_AUDIO_FORMAT = 4;
pub const AMFAF_U8P: AMF_AUDIO_FORMAT = 5;
pub const AMFAF_S16P: AMF_AUDIO_FORMAT = 6;
pub const AMFAF_S32P: AMF_AUDIO_FORMAT = 7;
pub const AMFAF_FLTP: AMF_AUDIO_FORMAT = 8;
pub const AMFAF_DBLP: AMF_AUDIO_FORMAT = 9;
pub const AMFAF_FIRST: AMF_AUDIO_FORMAT = 0;
pub const AMFAF_LAST: AMF_AUDIO_FORMAT = 9;
pub type AMF_AUDIO_FORMAT = ::std::os::raw::c_int;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFAudioBufferObserverVtbl {
    pub OnBufferDataRelease: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFAudioBufferObserver, pBuffer: *mut AMFAudioBuffer),
    >,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFAudioBufferObserverVtbl"]
        [::std::mem::size_of::<AMFAudioBufferObserverVtbl>() - 8usize];
    ["Alignment of AMFAudioBufferObserverVtbl"]
        [::std::mem::align_of::<AMFAudioBufferObserverVtbl>() - 8usize];
    ["Offset of field: AMFAudioBufferObserverVtbl::OnBufferDataRelease"]
        [::std::mem::offset_of!(AMFAudioBufferObserverVtbl, OnBufferDataRelease) - 0usize];
};
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct AMFAudioBufferObserver {
    pub pVtbl: *const AMFAudioBufferObserverVtbl,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFAudioBufferObserver"][::std::mem::size_of::<AMFAudioBufferObserver>() - 8usize];
    ["Alignment of AMFAudioBufferObserver"]
        [::std::mem::align_of::<AMFAudioBufferObserver>() - 8usize];
    ["Offset of field: AMFAudioBufferObserver::pVtbl"]
        [::std::mem::offset_of!(AMFAudioBufferObserver, pVtbl) - 0usize];
};
impl Default for AMFAudioBufferObserver {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFAudioBufferVtbl {
    pub Acquire:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFAudioBuffer) -> amf_long>,
    pub Release:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFAudioBuffer) -> amf_long>,
    pub QueryInterface: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFAudioBuffer,
            interfaceID: *const AMFGuid,
            ppInterface: *mut *mut ::std::os::raw::c_void,
        ) -> AMF_RESULT,
    >,
    pub SetProperty: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFAudioBuffer,
            name: *const wchar_t,
            value: AMFVariantStruct,
        ) -> AMF_RESULT,
    >,
    pub GetProperty: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFAudioBuffer,
            name: *const wchar_t,
            pValue: *mut AMFVariantStruct,
        ) -> AMF_RESULT,
    >,
    pub HasProperty: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFAudioBuffer, name: *const wchar_t) -> amf_bool,
    >,
    pub GetPropertyCount:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFAudioBuffer) -> amf_size>,
    pub GetPropertyAt: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFAudioBuffer,
            index: amf_size,
            name: *mut wchar_t,
            nameSize: amf_size,
            pValue: *mut AMFVariantStruct,
        ) -> AMF_RESULT,
    >,
    pub Clear:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFAudioBuffer) -> AMF_RESULT>,
    pub AddTo: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFAudioBuffer,
            pDest: *mut AMFPropertyStorage,
            overwrite: amf_bool,
            deep: amf_bool,
        ) -> AMF_RESULT,
    >,
    pub CopyTo: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFAudioBuffer,
            pDest: *mut AMFPropertyStorage,
            deep: amf_bool,
        ) -> AMF_RESULT,
    >,
    pub AddObserver: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFAudioBuffer,
            pObserver: *mut AMFPropertyStorageObserver,
        ),
    >,
    pub RemoveObserver: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFAudioBuffer,
            pObserver: *mut AMFPropertyStorageObserver,
        ),
    >,
    pub GetMemoryType:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFAudioBuffer) -> AMF_MEMORY_TYPE>,
    pub Duplicate: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFAudioBuffer,
            type_: AMF_MEMORY_TYPE,
            ppData: *mut *mut AMFData,
        ) -> AMF_RESULT,
    >,
    pub Convert: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFAudioBuffer, type_: AMF_MEMORY_TYPE) -> AMF_RESULT,
    >,
    pub Interop: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFAudioBuffer, type_: AMF_MEMORY_TYPE) -> AMF_RESULT,
    >,
    pub GetDataType:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFAudioBuffer) -> AMF_DATA_TYPE>,
    pub IsReusable:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFAudioBuffer) -> amf_bool>,
    pub SetPts:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFAudioBuffer, pts: amf_pts)>,
    pub GetPts: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFAudioBuffer) -> amf_pts>,
    pub SetDuration:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFAudioBuffer, duration: amf_pts)>,
    pub GetDuration:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFAudioBuffer) -> amf_pts>,
    pub GetSampleCount:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFAudioBuffer) -> amf_int32>,
    pub GetSampleRate:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFAudioBuffer) -> amf_int32>,
    pub GetChannelCount:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFAudioBuffer) -> amf_int32>,
    pub GetSampleFormat:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFAudioBuffer) -> AMF_AUDIO_FORMAT>,
    pub GetSampleSize:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFAudioBuffer) -> amf_int32>,
    pub GetChannelLayout:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFAudioBuffer) -> amf_uint32>,
    pub GetNative: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFAudioBuffer) -> *mut ::std::os::raw::c_void,
    >,
    pub GetSize:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFAudioBuffer) -> amf_size>,
    pub AddObserver_AudioBuffer: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFAudioBuffer, pObserver: *mut AMFAudioBufferObserver),
    >,
    pub RemoveObserver_AudioBuffer: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFAudioBuffer, pObserver: *mut AMFAudioBufferObserver),
    >,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFAudioBufferVtbl"][::std::mem::size_of::<AMFAudioBufferVtbl>() - 264usize];
    ["Alignment of AMFAudioBufferVtbl"][::std::mem::align_of::<AMFAudioBufferVtbl>() - 8usize];
    ["Offset of field: AMFAudioBufferVtbl::Acquire"]
        [::std::mem::offset_of!(AMFAudioBufferVtbl, Acquire) - 0usize];
    ["Offset of field: AMFAudioBufferVtbl::Release"]
        [::std::mem::offset_of!(AMFAudioBufferVtbl, Release) - 8usize];
    ["Offset of field: AMFAudioBufferVtbl::QueryInterface"]
        [::std::mem::offset_of!(AMFAudioBufferVtbl, QueryInterface) - 16usize];
    ["Offset of field: AMFAudioBufferVtbl::SetProperty"]
        [::std::mem::offset_of!(AMFAudioBufferVtbl, SetProperty) - 24usize];
    ["Offset of field: AMFAudioBufferVtbl::GetProperty"]
        [::std::mem::offset_of!(AMFAudioBufferVtbl, GetProperty) - 32usize];
    ["Offset of field: AMFAudioBufferVtbl::HasProperty"]
        [::std::mem::offset_of!(AMFAudioBufferVtbl, HasProperty) - 40usize];
    ["Offset of field: AMFAudioBufferVtbl::GetPropertyCount"]
        [::std::mem::offset_of!(AMFAudioBufferVtbl, GetPropertyCount) - 48usize];
    ["Offset of field: AMFAudioBufferVtbl::GetPropertyAt"]
        [::std::mem::offset_of!(AMFAudioBufferVtbl, GetPropertyAt) - 56usize];
    ["Offset of field: AMFAudioBufferVtbl::Clear"]
        [::std::mem::offset_of!(AMFAudioBufferVtbl, Clear) - 64usize];
    ["Offset of field: AMFAudioBufferVtbl::AddTo"]
        [::std::mem::offset_of!(AMFAudioBufferVtbl, AddTo) - 72usize];
    ["Offset of field: AMFAudioBufferVtbl::CopyTo"]
        [::std::mem::offset_of!(AMFAudioBufferVtbl, CopyTo) - 80usize];
    ["Offset of field: AMFAudioBufferVtbl::AddObserver"]
        [::std::mem::offset_of!(AMFAudioBufferVtbl, AddObserver) - 88usize];
    ["Offset of field: AMFAudioBufferVtbl::RemoveObserver"]
        [::std::mem::offset_of!(AMFAudioBufferVtbl, RemoveObserver) - 96usize];
    ["Offset of field: AMFAudioBufferVtbl::GetMemoryType"]
        [::std::mem::offset_of!(AMFAudioBufferVtbl, GetMemoryType) - 104usize];
    ["Offset of field: AMFAudioBufferVtbl::Duplicate"]
        [::std::mem::offset_of!(AMFAudioBufferVtbl, Duplicate) - 112usize];
    ["Offset of field: AMFAudioBufferVtbl::Convert"]
        [::std::mem::offset_of!(AMFAudioBufferVtbl, Convert) - 120usize];
    ["Offset of field: AMFAudioBufferVtbl::Interop"]
        [::std::mem::offset_of!(AMFAudioBufferVtbl, Interop) - 128usize];
    ["Offset of field: AMFAudioBufferVtbl::GetDataType"]
        [::std::mem::offset_of!(AMFAudioBufferVtbl, GetDataType) - 136usize];
    ["Offset of field: AMFAudioBufferVtbl::IsReusable"]
        [::std::mem::offset_of!(AMFAudioBufferVtbl, IsReusable) - 144usize];
    ["Offset of field: AMFAudioBufferVtbl::SetPts"]
        [::std::mem::offset_of!(AMFAudioBufferVtbl, SetPts) - 152usize];
    ["Offset of field: AMFAudioBufferVtbl::GetPts"]
        [::std::mem::offset_of!(AMFAudioBufferVtbl, GetPts) - 160usize];
    ["Offset of field: AMFAudioBufferVtbl::SetDuration"]
        [::std::mem::offset_of!(AMFAudioBufferVtbl, SetDuration) - 168usize];
    ["Offset of field: AMFAudioBufferVtbl::GetDuration"]
        [::std::mem::offset_of!(AMFAudioBufferVtbl, GetDuration) - 176usize];
    ["Offset of field: AMFAudioBufferVtbl::GetSampleCount"]
        [::std::mem::offset_of!(AMFAudioBufferVtbl, GetSampleCount) - 184usize];
    ["Offset of field: AMFAudioBufferVtbl::GetSampleRate"]
        [::std::mem::offset_of!(AMFAudioBufferVtbl, GetSampleRate) - 192usize];
    ["Offset of field: AMFAudioBufferVtbl::GetChannelCount"]
        [::std::mem::offset_of!(AMFAudioBufferVtbl, GetChannelCount) - 200usize];
    ["Offset of field: AMFAudioBufferVtbl::GetSampleFormat"]
        [::std::mem::offset_of!(AMFAudioBufferVtbl, GetSampleFormat) - 208usize];
    ["Offset of field: AMFAudioBufferVtbl::GetSampleSize"]
        [::std::mem::offset_of!(AMFAudioBufferVtbl, GetSampleSize) - 216usize];
    ["Offset of field: AMFAudioBufferVtbl::GetChannelLayout"]
        [::std::mem::offset_of!(AMFAudioBufferVtbl, GetChannelLayout) - 224usize];
    ["Offset of field: AMFAudioBufferVtbl::GetNative"]
        [::std::mem::offset_of!(AMFAudioBufferVtbl, GetNative) - 232usize];
    ["Offset of field: AMFAudioBufferVtbl::GetSize"]
        [::std::mem::offset_of!(AMFAudioBufferVtbl, GetSize) - 240usize];
    ["Offset of field: AMFAudioBufferVtbl::AddObserver_AudioBuffer"]
        [::std::mem::offset_of!(AMFAudioBufferVtbl, AddObserver_AudioBuffer) - 248usize];
    ["Offset of field: AMFAudioBufferVtbl::RemoveObserver_AudioBuffer"]
        [::std::mem::offset_of!(AMFAudioBufferVtbl, RemoveObserver_AudioBuffer) - 256usize];
};
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct AMFAudioBuffer {
    pub pVtbl: *const AMFAudioBufferVtbl,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFAudioBuffer"][::std::mem::size_of::<AMFAudioBuffer>() - 8usize];
    ["Alignment of AMFAudioBuffer"][::std::mem::align_of::<AMFAudioBuffer>() - 8usize];
    ["Offset of field: AMFAudioBuffer::pVtbl"]
        [::std::mem::offset_of!(AMFAudioBuffer, pVtbl) - 0usize];
};
impl Default for AMFAudioBuffer {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub const AMF_PLANE_UNKNOWN: AMF_PLANE_TYPE = 0;
pub const AMF_PLANE_PACKED: AMF_PLANE_TYPE = 1;
pub const AMF_PLANE_Y: AMF_PLANE_TYPE = 2;
pub const AMF_PLANE_UV: AMF_PLANE_TYPE = 3;
pub const AMF_PLANE_U: AMF_PLANE_TYPE = 4;
pub const AMF_PLANE_V: AMF_PLANE_TYPE = 5;
pub type AMF_PLANE_TYPE = ::std::os::raw::c_uint;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFPlaneVtbl {
    pub Acquire: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFPlane) -> amf_long>,
    pub Release: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFPlane) -> amf_long>,
    pub QueryInterface: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFPlane,
            interfaceID: *const AMFGuid,
            ppInterface: *mut *mut ::std::os::raw::c_void,
        ) -> AMF_RESULT,
    >,
    pub GetType:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFPlane) -> AMF_PLANE_TYPE>,
    pub GetNative: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFPlane) -> *mut ::std::os::raw::c_void,
    >,
    pub GetPixelSizeInBytes:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFPlane) -> amf_int32>,
    pub GetOffsetX: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFPlane) -> amf_int32>,
    pub GetOffsetY: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFPlane) -> amf_int32>,
    pub GetWidth: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFPlane) -> amf_int32>,
    pub GetHeight: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFPlane) -> amf_int32>,
    pub GetHPitch: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFPlane) -> amf_int32>,
    pub GetVPitch: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFPlane) -> amf_int32>,
    pub IsTiled: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFPlane) -> amf_bool>,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFPlaneVtbl"][::std::mem::size_of::<AMFPlaneVtbl>() - 104usize];
    ["Alignment of AMFPlaneVtbl"][::std::mem::align_of::<AMFPlaneVtbl>() - 8usize];
    ["Offset of field: AMFPlaneVtbl::Acquire"]
        [::std::mem::offset_of!(AMFPlaneVtbl, Acquire) - 0usize];
    ["Offset of field: AMFPlaneVtbl::Release"]
        [::std::mem::offset_of!(AMFPlaneVtbl, Release) - 8usize];
    ["Offset of field: AMFPlaneVtbl::QueryInterface"]
        [::std::mem::offset_of!(AMFPlaneVtbl, QueryInterface) - 16usize];
    ["Offset of field: AMFPlaneVtbl::GetType"]
        [::std::mem::offset_of!(AMFPlaneVtbl, GetType) - 24usize];
    ["Offset of field: AMFPlaneVtbl::GetNative"]
        [::std::mem::offset_of!(AMFPlaneVtbl, GetNative) - 32usize];
    ["Offset of field: AMFPlaneVtbl::GetPixelSizeInBytes"]
        [::std::mem::offset_of!(AMFPlaneVtbl, GetPixelSizeInBytes) - 40usize];
    ["Offset of field: AMFPlaneVtbl::GetOffsetX"]
        [::std::mem::offset_of!(AMFPlaneVtbl, GetOffsetX) - 48usize];
    ["Offset of field: AMFPlaneVtbl::GetOffsetY"]
        [::std::mem::offset_of!(AMFPlaneVtbl, GetOffsetY) - 56usize];
    ["Offset of field: AMFPlaneVtbl::GetWidth"]
        [::std::mem::offset_of!(AMFPlaneVtbl, GetWidth) - 64usize];
    ["Offset of field: AMFPlaneVtbl::GetHeight"]
        [::std::mem::offset_of!(AMFPlaneVtbl, GetHeight) - 72usize];
    ["Offset of field: AMFPlaneVtbl::GetHPitch"]
        [::std::mem::offset_of!(AMFPlaneVtbl, GetHPitch) - 80usize];
    ["Offset of field: AMFPlaneVtbl::GetVPitch"]
        [::std::mem::offset_of!(AMFPlaneVtbl, GetVPitch) - 88usize];
    ["Offset of field: AMFPlaneVtbl::IsTiled"]
        [::std::mem::offset_of!(AMFPlaneVtbl, IsTiled) - 96usize];
};
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct AMFPlane {
    pub pVtbl: *const AMFPlaneVtbl,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFPlane"][::std::mem::size_of::<AMFPlane>() - 8usize];
    ["Alignment of AMFPlane"][::std::mem::align_of::<AMFPlane>() - 8usize];
    ["Offset of field: AMFPlane::pVtbl"][::std::mem::offset_of!(AMFPlane, pVtbl) - 0usize];
};
impl Default for AMFPlane {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub const AMF_SURFACE_UNKNOWN: AMF_SURFACE_FORMAT = 0;
pub const AMF_SURFACE_NV12: AMF_SURFACE_FORMAT = 1;
pub const AMF_SURFACE_YV12: AMF_SURFACE_FORMAT = 2;
pub const AMF_SURFACE_BGRA: AMF_SURFACE_FORMAT = 3;
pub const AMF_SURFACE_ARGB: AMF_SURFACE_FORMAT = 4;
pub const AMF_SURFACE_RGBA: AMF_SURFACE_FORMAT = 5;
pub const AMF_SURFACE_GRAY8: AMF_SURFACE_FORMAT = 6;
pub const AMF_SURFACE_YUV420P: AMF_SURFACE_FORMAT = 7;
pub const AMF_SURFACE_U8V8: AMF_SURFACE_FORMAT = 8;
pub const AMF_SURFACE_YUY2: AMF_SURFACE_FORMAT = 9;
pub const AMF_SURFACE_P010: AMF_SURFACE_FORMAT = 10;
pub const AMF_SURFACE_RGBA_F16: AMF_SURFACE_FORMAT = 11;
pub const AMF_SURFACE_UYVY: AMF_SURFACE_FORMAT = 12;
pub const AMF_SURFACE_R10G10B10A2: AMF_SURFACE_FORMAT = 13;
pub const AMF_SURFACE_Y210: AMF_SURFACE_FORMAT = 14;
pub const AMF_SURFACE_AYUV: AMF_SURFACE_FORMAT = 15;
pub const AMF_SURFACE_Y410: AMF_SURFACE_FORMAT = 16;
pub const AMF_SURFACE_Y416: AMF_SURFACE_FORMAT = 17;
pub const AMF_SURFACE_GRAY32: AMF_SURFACE_FORMAT = 18;
pub const AMF_SURFACE_P012: AMF_SURFACE_FORMAT = 19;
pub const AMF_SURFACE_P016: AMF_SURFACE_FORMAT = 20;
pub const AMF_SURFACE_Y216: AMF_SURFACE_FORMAT = 21;
pub const AMF_SURFACE_R16G16: AMF_SURFACE_FORMAT = 22;
pub const AMF_SURFACE_R24G8: AMF_SURFACE_FORMAT = 23;
pub const AMF_SURFACE_R32: AMF_SURFACE_FORMAT = 24;
pub const AMF_SURFACE_R16: AMF_SURFACE_FORMAT = 25;
pub const AMF_SURFACE_R32G8X24: AMF_SURFACE_FORMAT = 26;
pub const AMF_SURFACE_FIRST: AMF_SURFACE_FORMAT = 1;
pub const AMF_SURFACE_LAST: AMF_SURFACE_FORMAT = 26;
pub type AMF_SURFACE_FORMAT = ::std::os::raw::c_uint;
pub const AMF_FRAME_STEREO_FLAG: AMF_FRAME_TYPE = 268435456;
pub const AMF_FRAME_LEFT_FLAG: AMF_FRAME_TYPE = 805306368;
pub const AMF_FRAME_RIGHT_FLAG: AMF_FRAME_TYPE = 1342177280;
pub const AMF_FRAME_BOTH_FLAG: AMF_FRAME_TYPE = 1879048192;
pub const AMF_FRAME_INTERLEAVED_FLAG: AMF_FRAME_TYPE = 16777216;
pub const AMF_FRAME_FIELD_FLAG: AMF_FRAME_TYPE = 33554432;
pub const AMF_FRAME_EVEN_FLAG: AMF_FRAME_TYPE = 67108864;
pub const AMF_FRAME_ODD_FLAG: AMF_FRAME_TYPE = 134217728;
pub const AMF_FRAME_UNKNOWN: AMF_FRAME_TYPE = -1;
pub const AMF_FRAME_PROGRESSIVE: AMF_FRAME_TYPE = 0;
pub const AMF_FRAME_INTERLEAVED_EVEN_FIRST: AMF_FRAME_TYPE = 83886080;
pub const AMF_FRAME_INTERLEAVED_ODD_FIRST: AMF_FRAME_TYPE = 150994944;
pub const AMF_FRAME_FIELD_SINGLE_EVEN: AMF_FRAME_TYPE = 100663296;
pub const AMF_FRAME_FIELD_SINGLE_ODD: AMF_FRAME_TYPE = 167772160;
pub const AMF_FRAME_STEREO_LEFT: AMF_FRAME_TYPE = 805306368;
pub const AMF_FRAME_STEREO_RIGHT: AMF_FRAME_TYPE = 1342177280;
pub const AMF_FRAME_STEREO_BOTH: AMF_FRAME_TYPE = 1879048192;
pub const AMF_FRAME_INTERLEAVED_EVEN_FIRST_STEREO_LEFT: AMF_FRAME_TYPE = 889192448;
pub const AMF_FRAME_INTERLEAVED_EVEN_FIRST_STEREO_RIGHT: AMF_FRAME_TYPE = 1426063360;
pub const AMF_FRAME_INTERLEAVED_EVEN_FIRST_STEREO_BOTH: AMF_FRAME_TYPE = 1962934272;
pub const AMF_FRAME_INTERLEAVED_ODD_FIRST_STEREO_LEFT: AMF_FRAME_TYPE = 956301312;
pub const AMF_FRAME_INTERLEAVED_ODD_FIRST_STEREO_RIGHT: AMF_FRAME_TYPE = 1493172224;
pub const AMF_FRAME_INTERLEAVED_ODD_FIRST_STEREO_BOTH: AMF_FRAME_TYPE = 2030043136;
pub type AMF_FRAME_TYPE = ::std::os::raw::c_int;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFSurfaceObserverVtbl {
    pub OnSurfaceDataRelease: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFSurfaceObserver, pSurface: *mut AMFSurface),
    >,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFSurfaceObserverVtbl"][::std::mem::size_of::<AMFSurfaceObserverVtbl>() - 8usize];
    ["Alignment of AMFSurfaceObserverVtbl"]
        [::std::mem::align_of::<AMFSurfaceObserverVtbl>() - 8usize];
    ["Offset of field: AMFSurfaceObserverVtbl::OnSurfaceDataRelease"]
        [::std::mem::offset_of!(AMFSurfaceObserverVtbl, OnSurfaceDataRelease) - 0usize];
};
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct AMFSurfaceObserver {
    pub pVtbl: *const AMFSurfaceObserverVtbl,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFSurfaceObserver"][::std::mem::size_of::<AMFSurfaceObserver>() - 8usize];
    ["Alignment of AMFSurfaceObserver"][::std::mem::align_of::<AMFSurfaceObserver>() - 8usize];
    ["Offset of field: AMFSurfaceObserver::pVtbl"]
        [::std::mem::offset_of!(AMFSurfaceObserver, pVtbl) - 0usize];
};
impl Default for AMFSurfaceObserver {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFSurfaceVtbl {
    pub Acquire: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFSurface) -> amf_long>,
    pub Release: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFSurface) -> amf_long>,
    pub QueryInterface: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFSurface,
            interfaceID: *const AMFGuid,
            ppInterface: *mut *mut ::std::os::raw::c_void,
        ) -> AMF_RESULT,
    >,
    pub SetProperty: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFSurface,
            name: *const wchar_t,
            value: AMFVariantStruct,
        ) -> AMF_RESULT,
    >,
    pub GetProperty: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFSurface,
            name: *const wchar_t,
            pValue: *mut AMFVariantStruct,
        ) -> AMF_RESULT,
    >,
    pub HasProperty: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFSurface, name: *const wchar_t) -> amf_bool,
    >,
    pub GetPropertyCount:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFSurface) -> amf_size>,
    pub GetPropertyAt: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFSurface,
            index: amf_size,
            name: *mut wchar_t,
            nameSize: amf_size,
            pValue: *mut AMFVariantStruct,
        ) -> AMF_RESULT,
    >,
    pub Clear: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFSurface) -> AMF_RESULT>,
    pub AddTo: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFSurface,
            pDest: *mut AMFPropertyStorage,
            overwrite: amf_bool,
            deep: amf_bool,
        ) -> AMF_RESULT,
    >,
    pub CopyTo: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFSurface,
            pDest: *mut AMFPropertyStorage,
            deep: amf_bool,
        ) -> AMF_RESULT,
    >,
    pub AddObserver: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFSurface, pObserver: *mut AMFPropertyStorageObserver),
    >,
    pub RemoveObserver: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFSurface, pObserver: *mut AMFPropertyStorageObserver),
    >,
    pub GetMemoryType:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFSurface) -> AMF_MEMORY_TYPE>,
    pub Duplicate: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFSurface,
            type_: AMF_MEMORY_TYPE,
            ppData: *mut *mut AMFData,
        ) -> AMF_RESULT,
    >,
    pub Convert: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFSurface, type_: AMF_MEMORY_TYPE) -> AMF_RESULT,
    >,
    pub Interop: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFSurface, type_: AMF_MEMORY_TYPE) -> AMF_RESULT,
    >,
    pub GetDataType:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFSurface) -> AMF_DATA_TYPE>,
    pub IsReusable: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFSurface) -> amf_bool>,
    pub SetPts: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFSurface, pts: amf_pts)>,
    pub GetPts: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFSurface) -> amf_pts>,
    pub SetDuration:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFSurface, duration: amf_pts)>,
    pub GetDuration: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFSurface) -> amf_pts>,
    pub GetFormat:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFSurface) -> AMF_SURFACE_FORMAT>,
    pub GetPlanesCount:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFSurface) -> amf_size>,
    pub GetPlaneAt: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFSurface, index: amf_size) -> *mut AMFPlane,
    >,
    pub GetPlane: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFSurface, type_: AMF_PLANE_TYPE) -> *mut AMFPlane,
    >,
    pub GetFrameType:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFSurface) -> AMF_FRAME_TYPE>,
    pub SetFrameType:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFSurface, type_: AMF_FRAME_TYPE)>,
    pub SetCrop: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFSurface,
            x: amf_int32,
            y: amf_int32,
            width: amf_int32,
            height: amf_int32,
        ) -> AMF_RESULT,
    >,
    pub CopySurfaceRegion: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFSurface,
            pDest: *mut AMFSurface,
            dstX: amf_int32,
            dstY: amf_int32,
            srcX: amf_int32,
            srcY: amf_int32,
            width: amf_int32,
            height: amf_int32,
        ) -> AMF_RESULT,
    >,
    pub AddObserver_Surface: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFSurface, pObserver: *mut AMFSurfaceObserver),
    >,
    pub RemoveObserver_Surface: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFSurface, pObserver: *mut AMFSurfaceObserver),
    >,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFSurfaceVtbl"][::std::mem::size_of::<AMFSurfaceVtbl>() - 264usize];
    ["Alignment of AMFSurfaceVtbl"][::std::mem::align_of::<AMFSurfaceVtbl>() - 8usize];
    ["Offset of field: AMFSurfaceVtbl::Acquire"]
        [::std::mem::offset_of!(AMFSurfaceVtbl, Acquire) - 0usize];
    ["Offset of field: AMFSurfaceVtbl::Release"]
        [::std::mem::offset_of!(AMFSurfaceVtbl, Release) - 8usize];
    ["Offset of field: AMFSurfaceVtbl::QueryInterface"]
        [::std::mem::offset_of!(AMFSurfaceVtbl, QueryInterface) - 16usize];
    ["Offset of field: AMFSurfaceVtbl::SetProperty"]
        [::std::mem::offset_of!(AMFSurfaceVtbl, SetProperty) - 24usize];
    ["Offset of field: AMFSurfaceVtbl::GetProperty"]
        [::std::mem::offset_of!(AMFSurfaceVtbl, GetProperty) - 32usize];
    ["Offset of field: AMFSurfaceVtbl::HasProperty"]
        [::std::mem::offset_of!(AMFSurfaceVtbl, HasProperty) - 40usize];
    ["Offset of field: AMFSurfaceVtbl::GetPropertyCount"]
        [::std::mem::offset_of!(AMFSurfaceVtbl, GetPropertyCount) - 48usize];
    ["Offset of field: AMFSurfaceVtbl::GetPropertyAt"]
        [::std::mem::offset_of!(AMFSurfaceVtbl, GetPropertyAt) - 56usize];
    ["Offset of field: AMFSurfaceVtbl::Clear"]
        [::std::mem::offset_of!(AMFSurfaceVtbl, Clear) - 64usize];
    ["Offset of field: AMFSurfaceVtbl::AddTo"]
        [::std::mem::offset_of!(AMFSurfaceVtbl, AddTo) - 72usize];
    ["Offset of field: AMFSurfaceVtbl::CopyTo"]
        [::std::mem::offset_of!(AMFSurfaceVtbl, CopyTo) - 80usize];
    ["Offset of field: AMFSurfaceVtbl::AddObserver"]
        [::std::mem::offset_of!(AMFSurfaceVtbl, AddObserver) - 88usize];
    ["Offset of field: AMFSurfaceVtbl::RemoveObserver"]
        [::std::mem::offset_of!(AMFSurfaceVtbl, RemoveObserver) - 96usize];
    ["Offset of field: AMFSurfaceVtbl::GetMemoryType"]
        [::std::mem::offset_of!(AMFSurfaceVtbl, GetMemoryType) - 104usize];
    ["Offset of field: AMFSurfaceVtbl::Duplicate"]
        [::std::mem::offset_of!(AMFSurfaceVtbl, Duplicate) - 112usize];
    ["Offset of field: AMFSurfaceVtbl::Convert"]
        [::std::mem::offset_of!(AMFSurfaceVtbl, Convert) - 120usize];
    ["Offset of field: AMFSurfaceVtbl::Interop"]
        [::std::mem::offset_of!(AMFSurfaceVtbl, Interop) - 128usize];
    ["Offset of field: AMFSurfaceVtbl::GetDataType"]
        [::std::mem::offset_of!(AMFSurfaceVtbl, GetDataType) - 136usize];
    ["Offset of field: AMFSurfaceVtbl::IsReusable"]
        [::std::mem::offset_of!(AMFSurfaceVtbl, IsReusable) - 144usize];
    ["Offset of field: AMFSurfaceVtbl::SetPts"]
        [::std::mem::offset_of!(AMFSurfaceVtbl, SetPts) - 152usize];
    ["Offset of field: AMFSurfaceVtbl::GetPts"]
        [::std::mem::offset_of!(AMFSurfaceVtbl, GetPts) - 160usize];
    ["Offset of field: AMFSurfaceVtbl::SetDuration"]
        [::std::mem::offset_of!(AMFSurfaceVtbl, SetDuration) - 168usize];
    ["Offset of field: AMFSurfaceVtbl::GetDuration"]
        [::std::mem::offset_of!(AMFSurfaceVtbl, GetDuration) - 176usize];
    ["Offset of field: AMFSurfaceVtbl::GetFormat"]
        [::std::mem::offset_of!(AMFSurfaceVtbl, GetFormat) - 184usize];
    ["Offset of field: AMFSurfaceVtbl::GetPlanesCount"]
        [::std::mem::offset_of!(AMFSurfaceVtbl, GetPlanesCount) - 192usize];
    ["Offset of field: AMFSurfaceVtbl::GetPlaneAt"]
        [::std::mem::offset_of!(AMFSurfaceVtbl, GetPlaneAt) - 200usize];
    ["Offset of field: AMFSurfaceVtbl::GetPlane"]
        [::std::mem::offset_of!(AMFSurfaceVtbl, GetPlane) - 208usize];
    ["Offset of field: AMFSurfaceVtbl::GetFrameType"]
        [::std::mem::offset_of!(AMFSurfaceVtbl, GetFrameType) - 216usize];
    ["Offset of field: AMFSurfaceVtbl::SetFrameType"]
        [::std::mem::offset_of!(AMFSurfaceVtbl, SetFrameType) - 224usize];
    ["Offset of field: AMFSurfaceVtbl::SetCrop"]
        [::std::mem::offset_of!(AMFSurfaceVtbl, SetCrop) - 232usize];
    ["Offset of field: AMFSurfaceVtbl::CopySurfaceRegion"]
        [::std::mem::offset_of!(AMFSurfaceVtbl, CopySurfaceRegion) - 240usize];
    ["Offset of field: AMFSurfaceVtbl::AddObserver_Surface"]
        [::std::mem::offset_of!(AMFSurfaceVtbl, AddObserver_Surface) - 248usize];
    ["Offset of field: AMFSurfaceVtbl::RemoveObserver_Surface"]
        [::std::mem::offset_of!(AMFSurfaceVtbl, RemoveObserver_Surface) - 256usize];
};
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct AMFSurface {
    pub pVtbl: *const AMFSurfaceVtbl,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFSurface"][::std::mem::size_of::<AMFSurface>() - 8usize];
    ["Alignment of AMFSurface"][::std::mem::align_of::<AMFSurface>() - 8usize];
    ["Offset of field: AMFSurface::pVtbl"][::std::mem::offset_of!(AMFSurface, pVtbl) - 0usize];
};
impl Default for AMFSurface {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type AMF_KERNEL_ID = amf_uint64;
pub const AMF_CHANNEL_ORDER_INVALID: AMF_CHANNEL_ORDER = 0;
pub const AMF_CHANNEL_ORDER_R: AMF_CHANNEL_ORDER = 1;
pub const AMF_CHANNEL_ORDER_RG: AMF_CHANNEL_ORDER = 2;
pub const AMF_CHANNEL_ORDER_BGRA: AMF_CHANNEL_ORDER = 3;
pub const AMF_CHANNEL_ORDER_RGBA: AMF_CHANNEL_ORDER = 4;
pub const AMF_CHANNEL_ORDER_ARGB: AMF_CHANNEL_ORDER = 5;
pub const AMF_CHANNEL_ORDER_YUY2: AMF_CHANNEL_ORDER = 6;
pub const AMF_CHANNEL_ORDER_ABGR: AMF_CHANNEL_ORDER = 7;
pub type AMF_CHANNEL_ORDER = ::std::os::raw::c_uint;
pub const AMF_CHANNEL_INVALID: AMF_CHANNEL_TYPE = 0;
pub const AMF_CHANNEL_UNSIGNED_INT8: AMF_CHANNEL_TYPE = 1;
pub const AMF_CHANNEL_UNSIGNED_INT32: AMF_CHANNEL_TYPE = 2;
pub const AMF_CHANNEL_UNORM_INT8: AMF_CHANNEL_TYPE = 3;
pub const AMF_CHANNEL_UNORM_INT16: AMF_CHANNEL_TYPE = 4;
pub const AMF_CHANNEL_SNORM_INT16: AMF_CHANNEL_TYPE = 5;
pub const AMF_CHANNEL_FLOAT: AMF_CHANNEL_TYPE = 6;
pub const AMF_CHANNEL_FLOAT16: AMF_CHANNEL_TYPE = 7;
pub const AMF_CHANNEL_UNSIGNED_INT16: AMF_CHANNEL_TYPE = 8;
pub const AMF_CHANNEL_UNORM_INT_101010: AMF_CHANNEL_TYPE = 9;
pub type AMF_CHANNEL_TYPE = ::std::os::raw::c_uint;
pub const AMF_ARGUMENT_ACCESS_READ: AMF_ARGUMENT_ACCESS_TYPE = 0;
pub const AMF_ARGUMENT_ACCESS_WRITE: AMF_ARGUMENT_ACCESS_TYPE = 1;
pub const AMF_ARGUMENT_ACCESS_READWRITE: AMF_ARGUMENT_ACCESS_TYPE = 2;
pub const AMF_ARGUMENT_ACCESS_READWRITE_MASK: AMF_ARGUMENT_ACCESS_TYPE = 65535;
pub const AMF_ARGUMENT_SAMPLER_LINEAR: AMF_ARGUMENT_ACCESS_TYPE = 268435456;
pub const AMF_ARGUMENT_SAMPLER_NORM_COORD: AMF_ARGUMENT_ACCESS_TYPE = 536870912;
pub const AMF_ARGUMENT_SAMPLER_POINT: AMF_ARGUMENT_ACCESS_TYPE = 1073741824;
pub const AMF_ARGUMENT_SAMPLER_MASK: AMF_ARGUMENT_ACCESS_TYPE = 4294901760;
pub type AMF_ARGUMENT_ACCESS_TYPE = ::std::os::raw::c_uint;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFComputeKernelVtbl {
    pub Acquire:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFComputeKernel) -> amf_long>,
    pub Release:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFComputeKernel) -> amf_long>,
    pub QueryInterface: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComputeKernel,
            interfaceID: *const AMFGuid,
            ppInterface: *mut *mut ::std::os::raw::c_void,
        ) -> AMF_RESULT,
    >,
    pub GetNative: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFComputeKernel) -> *mut ::std::os::raw::c_void,
    >,
    pub GetIDName:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFComputeKernel) -> *const wchar_t>,
    pub SetArgPlaneNative: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComputeKernel,
            index: amf_size,
            pPlane: *mut ::std::os::raw::c_void,
            eAccess: AMF_ARGUMENT_ACCESS_TYPE,
        ) -> AMF_RESULT,
    >,
    pub SetArgBufferNative: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComputeKernel,
            index: amf_size,
            pBuffer: *mut ::std::os::raw::c_void,
            eAccess: AMF_ARGUMENT_ACCESS_TYPE,
        ) -> AMF_RESULT,
    >,
    pub SetArgPlane: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComputeKernel,
            index: amf_size,
            pPlane: *mut AMFPlane,
            eAccess: AMF_ARGUMENT_ACCESS_TYPE,
        ) -> AMF_RESULT,
    >,
    pub SetArgBuffer: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComputeKernel,
            index: amf_size,
            pBuffer: *mut AMFBuffer,
            eAccess: AMF_ARGUMENT_ACCESS_TYPE,
        ) -> AMF_RESULT,
    >,
    pub SetArgInt32: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComputeKernel,
            index: amf_size,
            data: amf_int32,
        ) -> AMF_RESULT,
    >,
    pub SetArgInt64: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComputeKernel,
            index: amf_size,
            data: amf_int64,
        ) -> AMF_RESULT,
    >,
    pub SetArgFloat: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComputeKernel,
            index: amf_size,
            data: amf_float,
        ) -> AMF_RESULT,
    >,
    pub SetArgBlob: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComputeKernel,
            index: amf_size,
            dataSize: amf_size,
            pData: *const ::std::os::raw::c_void,
        ) -> AMF_RESULT,
    >,
    pub GetCompileWorkgroupSize: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComputeKernel,
            workgroupSize: *mut amf_size,
        ) -> AMF_RESULT,
    >,
    pub Enqueue: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComputeKernel,
            dimension: amf_size,
            globalOffset: *mut amf_size,
            globalSize: *mut amf_size,
            localSize: *mut amf_size,
        ) -> AMF_RESULT,
    >,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFComputeKernelVtbl"][::std::mem::size_of::<AMFComputeKernelVtbl>() - 120usize];
    ["Alignment of AMFComputeKernelVtbl"][::std::mem::align_of::<AMFComputeKernelVtbl>() - 8usize];
    ["Offset of field: AMFComputeKernelVtbl::Acquire"]
        [::std::mem::offset_of!(AMFComputeKernelVtbl, Acquire) - 0usize];
    ["Offset of field: AMFComputeKernelVtbl::Release"]
        [::std::mem::offset_of!(AMFComputeKernelVtbl, Release) - 8usize];
    ["Offset of field: AMFComputeKernelVtbl::QueryInterface"]
        [::std::mem::offset_of!(AMFComputeKernelVtbl, QueryInterface) - 16usize];
    ["Offset of field: AMFComputeKernelVtbl::GetNative"]
        [::std::mem::offset_of!(AMFComputeKernelVtbl, GetNative) - 24usize];
    ["Offset of field: AMFComputeKernelVtbl::GetIDName"]
        [::std::mem::offset_of!(AMFComputeKernelVtbl, GetIDName) - 32usize];
    ["Offset of field: AMFComputeKernelVtbl::SetArgPlaneNative"]
        [::std::mem::offset_of!(AMFComputeKernelVtbl, SetArgPlaneNative) - 40usize];
    ["Offset of field: AMFComputeKernelVtbl::SetArgBufferNative"]
        [::std::mem::offset_of!(AMFComputeKernelVtbl, SetArgBufferNative) - 48usize];
    ["Offset of field: AMFComputeKernelVtbl::SetArgPlane"]
        [::std::mem::offset_of!(AMFComputeKernelVtbl, SetArgPlane) - 56usize];
    ["Offset of field: AMFComputeKernelVtbl::SetArgBuffer"]
        [::std::mem::offset_of!(AMFComputeKernelVtbl, SetArgBuffer) - 64usize];
    ["Offset of field: AMFComputeKernelVtbl::SetArgInt32"]
        [::std::mem::offset_of!(AMFComputeKernelVtbl, SetArgInt32) - 72usize];
    ["Offset of field: AMFComputeKernelVtbl::SetArgInt64"]
        [::std::mem::offset_of!(AMFComputeKernelVtbl, SetArgInt64) - 80usize];
    ["Offset of field: AMFComputeKernelVtbl::SetArgFloat"]
        [::std::mem::offset_of!(AMFComputeKernelVtbl, SetArgFloat) - 88usize];
    ["Offset of field: AMFComputeKernelVtbl::SetArgBlob"]
        [::std::mem::offset_of!(AMFComputeKernelVtbl, SetArgBlob) - 96usize];
    ["Offset of field: AMFComputeKernelVtbl::GetCompileWorkgroupSize"]
        [::std::mem::offset_of!(AMFComputeKernelVtbl, GetCompileWorkgroupSize) - 104usize];
    ["Offset of field: AMFComputeKernelVtbl::Enqueue"]
        [::std::mem::offset_of!(AMFComputeKernelVtbl, Enqueue) - 112usize];
};
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct AMFComputeKernel {
    pub pVtbl: *const AMFComputeKernelVtbl,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFComputeKernel"][::std::mem::size_of::<AMFComputeKernel>() - 8usize];
    ["Alignment of AMFComputeKernel"][::std::mem::align_of::<AMFComputeKernel>() - 8usize];
    ["Offset of field: AMFComputeKernel::pVtbl"]
        [::std::mem::offset_of!(AMFComputeKernel, pVtbl) - 0usize];
};
impl Default for AMFComputeKernel {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFComputeSyncPointVtbl {
    pub Acquire:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFComputeSyncPoint) -> amf_long>,
    pub Release:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFComputeSyncPoint) -> amf_long>,
    pub QueryInterface: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComputeSyncPoint,
            interfaceID: *const AMFGuid,
            ppInterface: *mut *mut ::std::os::raw::c_void,
        ) -> AMF_RESULT,
    >,
    pub IsCompleted:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFComputeSyncPoint) -> amf_bool>,
    pub Wait: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFComputeSyncPoint)>,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFComputeSyncPointVtbl"][::std::mem::size_of::<AMFComputeSyncPointVtbl>() - 40usize];
    ["Alignment of AMFComputeSyncPointVtbl"]
        [::std::mem::align_of::<AMFComputeSyncPointVtbl>() - 8usize];
    ["Offset of field: AMFComputeSyncPointVtbl::Acquire"]
        [::std::mem::offset_of!(AMFComputeSyncPointVtbl, Acquire) - 0usize];
    ["Offset of field: AMFComputeSyncPointVtbl::Release"]
        [::std::mem::offset_of!(AMFComputeSyncPointVtbl, Release) - 8usize];
    ["Offset of field: AMFComputeSyncPointVtbl::QueryInterface"]
        [::std::mem::offset_of!(AMFComputeSyncPointVtbl, QueryInterface) - 16usize];
    ["Offset of field: AMFComputeSyncPointVtbl::IsCompleted"]
        [::std::mem::offset_of!(AMFComputeSyncPointVtbl, IsCompleted) - 24usize];
    ["Offset of field: AMFComputeSyncPointVtbl::Wait"]
        [::std::mem::offset_of!(AMFComputeSyncPointVtbl, Wait) - 32usize];
};
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct AMFComputeSyncPoint {
    pub pVtbl: *const AMFComputeSyncPointVtbl,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFComputeSyncPoint"][::std::mem::size_of::<AMFComputeSyncPoint>() - 8usize];
    ["Alignment of AMFComputeSyncPoint"][::std::mem::align_of::<AMFComputeSyncPoint>() - 8usize];
    ["Offset of field: AMFComputeSyncPoint::pVtbl"]
        [::std::mem::offset_of!(AMFComputeSyncPoint, pVtbl) - 0usize];
};
impl Default for AMFComputeSyncPoint {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFComputeVtbl {
    pub Acquire: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFCompute) -> amf_long>,
    pub Release: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFCompute) -> amf_long>,
    pub QueryInterface: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFCompute,
            interfaceID: *const AMFGuid,
            ppInterface: *mut *mut ::std::os::raw::c_void,
        ) -> AMF_RESULT,
    >,
    pub GetMemoryType:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFCompute) -> AMF_MEMORY_TYPE>,
    pub GetNativeContext: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFCompute) -> *mut ::std::os::raw::c_void,
    >,
    pub GetNativeDeviceID: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFCompute) -> *mut ::std::os::raw::c_void,
    >,
    pub GetNativeCommandQueue: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFCompute) -> *mut ::std::os::raw::c_void,
    >,
    pub GetKernel: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFCompute,
            kernelID: AMF_KERNEL_ID,
            kernel: *mut *mut AMFComputeKernel,
        ) -> AMF_RESULT,
    >,
    pub PutSyncPoint: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFCompute,
            ppSyncPoint: *mut *mut AMFComputeSyncPoint,
        ) -> AMF_RESULT,
    >,
    pub FinishQueue:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFCompute) -> AMF_RESULT>,
    pub FlushQueue:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFCompute) -> AMF_RESULT>,
    pub FillPlane: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFCompute,
            pPlane: *mut AMFPlane,
            origin: *const amf_size,
            region: *const amf_size,
            pColor: *const ::std::os::raw::c_void,
        ) -> AMF_RESULT,
    >,
    pub FillBuffer: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFCompute,
            pBuffer: *mut AMFBuffer,
            dstOffset: amf_size,
            dstSize: amf_size,
            pSourcePattern: *const ::std::os::raw::c_void,
            patternSize: amf_size,
        ) -> AMF_RESULT,
    >,
    pub ConvertPlaneToBuffer: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFCompute,
            pSrcPlane: *mut AMFPlane,
            ppDstBuffer: *mut *mut AMFBuffer,
        ) -> AMF_RESULT,
    >,
    pub CopyBuffer: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFCompute,
            pSrcBuffer: *mut AMFBuffer,
            srcOffset: amf_size,
            size: amf_size,
            pDstBuffer: *mut AMFBuffer,
            dstOffset: amf_size,
        ) -> AMF_RESULT,
    >,
    pub CopyPlane: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFCompute,
            pSrcPlane: *mut AMFPlane,
            srcOrigin: *const amf_size,
            region: *const amf_size,
            pDstPlane: *mut AMFPlane,
            dstOrigin: *const amf_size,
        ) -> AMF_RESULT,
    >,
    pub CopyBufferToHost: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFCompute,
            pSrcBuffer: *mut AMFBuffer,
            srcOffset: amf_size,
            size: amf_size,
            pDest: *mut ::std::os::raw::c_void,
            blocking: amf_bool,
        ) -> AMF_RESULT,
    >,
    pub CopyBufferFromHost: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFCompute,
            pSource: *const ::std::os::raw::c_void,
            size: amf_size,
            pDstBuffer: *mut AMFBuffer,
            dstOffsetInBytes: amf_size,
            blocking: amf_bool,
        ) -> AMF_RESULT,
    >,
    pub CopyPlaneToHost: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFCompute,
            pSrcPlane: *mut AMFPlane,
            origin: *const amf_size,
            region: *const amf_size,
            pDest: *mut ::std::os::raw::c_void,
            dstPitch: amf_size,
            blocking: amf_bool,
        ) -> AMF_RESULT,
    >,
    pub CopyPlaneFromHost: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFCompute,
            pSource: *mut ::std::os::raw::c_void,
            origin: *const amf_size,
            region: *const amf_size,
            srcPitch: amf_size,
            pDstPlane: *mut AMFPlane,
            blocking: amf_bool,
        ) -> AMF_RESULT,
    >,
    pub ConvertPlaneToPlane: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFCompute,
            pSrcPlane: *mut AMFPlane,
            ppDstPlane: *mut *mut AMFPlane,
            order: AMF_CHANNEL_ORDER,
            type_: AMF_CHANNEL_TYPE,
        ) -> AMF_RESULT,
    >,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFComputeVtbl"][::std::mem::size_of::<AMFComputeVtbl>() - 168usize];
    ["Alignment of AMFComputeVtbl"][::std::mem::align_of::<AMFComputeVtbl>() - 8usize];
    ["Offset of field: AMFComputeVtbl::Acquire"]
        [::std::mem::offset_of!(AMFComputeVtbl, Acquire) - 0usize];
    ["Offset of field: AMFComputeVtbl::Release"]
        [::std::mem::offset_of!(AMFComputeVtbl, Release) - 8usize];
    ["Offset of field: AMFComputeVtbl::QueryInterface"]
        [::std::mem::offset_of!(AMFComputeVtbl, QueryInterface) - 16usize];
    ["Offset of field: AMFComputeVtbl::GetMemoryType"]
        [::std::mem::offset_of!(AMFComputeVtbl, GetMemoryType) - 24usize];
    ["Offset of field: AMFComputeVtbl::GetNativeContext"]
        [::std::mem::offset_of!(AMFComputeVtbl, GetNativeContext) - 32usize];
    ["Offset of field: AMFComputeVtbl::GetNativeDeviceID"]
        [::std::mem::offset_of!(AMFComputeVtbl, GetNativeDeviceID) - 40usize];
    ["Offset of field: AMFComputeVtbl::GetNativeCommandQueue"]
        [::std::mem::offset_of!(AMFComputeVtbl, GetNativeCommandQueue) - 48usize];
    ["Offset of field: AMFComputeVtbl::GetKernel"]
        [::std::mem::offset_of!(AMFComputeVtbl, GetKernel) - 56usize];
    ["Offset of field: AMFComputeVtbl::PutSyncPoint"]
        [::std::mem::offset_of!(AMFComputeVtbl, PutSyncPoint) - 64usize];
    ["Offset of field: AMFComputeVtbl::FinishQueue"]
        [::std::mem::offset_of!(AMFComputeVtbl, FinishQueue) - 72usize];
    ["Offset of field: AMFComputeVtbl::FlushQueue"]
        [::std::mem::offset_of!(AMFComputeVtbl, FlushQueue) - 80usize];
    ["Offset of field: AMFComputeVtbl::FillPlane"]
        [::std::mem::offset_of!(AMFComputeVtbl, FillPlane) - 88usize];
    ["Offset of field: AMFComputeVtbl::FillBuffer"]
        [::std::mem::offset_of!(AMFComputeVtbl, FillBuffer) - 96usize];
    ["Offset of field: AMFComputeVtbl::ConvertPlaneToBuffer"]
        [::std::mem::offset_of!(AMFComputeVtbl, ConvertPlaneToBuffer) - 104usize];
    ["Offset of field: AMFComputeVtbl::CopyBuffer"]
        [::std::mem::offset_of!(AMFComputeVtbl, CopyBuffer) - 112usize];
    ["Offset of field: AMFComputeVtbl::CopyPlane"]
        [::std::mem::offset_of!(AMFComputeVtbl, CopyPlane) - 120usize];
    ["Offset of field: AMFComputeVtbl::CopyBufferToHost"]
        [::std::mem::offset_of!(AMFComputeVtbl, CopyBufferToHost) - 128usize];
    ["Offset of field: AMFComputeVtbl::CopyBufferFromHost"]
        [::std::mem::offset_of!(AMFComputeVtbl, CopyBufferFromHost) - 136usize];
    ["Offset of field: AMFComputeVtbl::CopyPlaneToHost"]
        [::std::mem::offset_of!(AMFComputeVtbl, CopyPlaneToHost) - 144usize];
    ["Offset of field: AMFComputeVtbl::CopyPlaneFromHost"]
        [::std::mem::offset_of!(AMFComputeVtbl, CopyPlaneFromHost) - 152usize];
    ["Offset of field: AMFComputeVtbl::ConvertPlaneToPlane"]
        [::std::mem::offset_of!(AMFComputeVtbl, ConvertPlaneToPlane) - 160usize];
};
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct AMFCompute {
    pub pVtbl: *const AMFComputeVtbl,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFCompute"][::std::mem::size_of::<AMFCompute>() - 8usize];
    ["Alignment of AMFCompute"][::std::mem::align_of::<AMFCompute>() - 8usize];
    ["Offset of field: AMFCompute::pVtbl"][::std::mem::offset_of!(AMFCompute, pVtbl) - 0usize];
};
impl Default for AMFCompute {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFProgramsVtbl {
    pub RegisterKernelSourceFile: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFPrograms,
            pKernelID: *mut AMF_KERNEL_ID,
            kernelid_name: *const wchar_t,
            kernelName: *const ::std::os::raw::c_char,
            filepath: *const wchar_t,
            options: *const ::std::os::raw::c_char,
        ) -> AMF_RESULT,
    >,
    pub RegisterKernelSource: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFPrograms,
            pKernelID: *mut AMF_KERNEL_ID,
            kernelid_name: *const wchar_t,
            kernelName: *const ::std::os::raw::c_char,
            dataSize: amf_size,
            data: *const amf_uint8,
            options: *const ::std::os::raw::c_char,
        ) -> AMF_RESULT,
    >,
    pub RegisterKernelBinary: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFPrograms,
            pKernelID: *mut AMF_KERNEL_ID,
            kernelid_name: *const wchar_t,
            kernelName: *const ::std::os::raw::c_char,
            dataSize: amf_size,
            data: *const amf_uint8,
            options: *const ::std::os::raw::c_char,
        ) -> AMF_RESULT,
    >,
    pub RegisterKernelSource1: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFPrograms,
            eMemoryType: AMF_MEMORY_TYPE,
            pKernelID: *mut AMF_KERNEL_ID,
            kernelid_name: *const wchar_t,
            kernelName: *const ::std::os::raw::c_char,
            dataSize: amf_size,
            data: *const amf_uint8,
            options: *const ::std::os::raw::c_char,
        ) -> AMF_RESULT,
    >,
    pub RegisterKernelBinary1: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFPrograms,
            eMemoryType: AMF_MEMORY_TYPE,
            pKernelID: *mut AMF_KERNEL_ID,
            kernelid_name: *const wchar_t,
            kernelName: *const ::std::os::raw::c_char,
            dataSize: amf_size,
            data: *const amf_uint8,
            options: *const ::std::os::raw::c_char,
        ) -> AMF_RESULT,
    >,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFProgramsVtbl"][::std::mem::size_of::<AMFProgramsVtbl>() - 40usize];
    ["Alignment of AMFProgramsVtbl"][::std::mem::align_of::<AMFProgramsVtbl>() - 8usize];
    ["Offset of field: AMFProgramsVtbl::RegisterKernelSourceFile"]
        [::std::mem::offset_of!(AMFProgramsVtbl, RegisterKernelSourceFile) - 0usize];
    ["Offset of field: AMFProgramsVtbl::RegisterKernelSource"]
        [::std::mem::offset_of!(AMFProgramsVtbl, RegisterKernelSource) - 8usize];
    ["Offset of field: AMFProgramsVtbl::RegisterKernelBinary"]
        [::std::mem::offset_of!(AMFProgramsVtbl, RegisterKernelBinary) - 16usize];
    ["Offset of field: AMFProgramsVtbl::RegisterKernelSource1"]
        [::std::mem::offset_of!(AMFProgramsVtbl, RegisterKernelSource1) - 24usize];
    ["Offset of field: AMFProgramsVtbl::RegisterKernelBinary1"]
        [::std::mem::offset_of!(AMFProgramsVtbl, RegisterKernelBinary1) - 32usize];
};
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct AMFPrograms {
    pub pVtbl: *const AMFProgramsVtbl,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFPrograms"][::std::mem::size_of::<AMFPrograms>() - 8usize];
    ["Alignment of AMFPrograms"][::std::mem::align_of::<AMFPrograms>() - 8usize];
    ["Offset of field: AMFPrograms::pVtbl"][::std::mem::offset_of!(AMFPrograms, pVtbl) - 0usize];
};
impl Default for AMFPrograms {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFComputeDeviceVtbl {
    pub Acquire:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFComputeDevice) -> amf_long>,
    pub Release:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFComputeDevice) -> amf_long>,
    pub QueryInterface: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComputeDevice,
            interfaceID: *const AMFGuid,
            ppInterface: *mut *mut ::std::os::raw::c_void,
        ) -> AMF_RESULT,
    >,
    pub SetProperty: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComputeDevice,
            name: *const wchar_t,
            value: AMFVariantStruct,
        ) -> AMF_RESULT,
    >,
    pub GetProperty: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComputeDevice,
            name: *const wchar_t,
            pValue: *mut AMFVariantStruct,
        ) -> AMF_RESULT,
    >,
    pub HasProperty: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFComputeDevice, name: *const wchar_t) -> amf_bool,
    >,
    pub GetPropertyCount:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFComputeDevice) -> amf_size>,
    pub GetPropertyAt: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComputeDevice,
            index: amf_size,
            name: *mut wchar_t,
            nameSize: amf_size,
            pValue: *mut AMFVariantStruct,
        ) -> AMF_RESULT,
    >,
    pub Clear:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFComputeDevice) -> AMF_RESULT>,
    pub AddTo: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComputeDevice,
            pDest: *mut AMFPropertyStorage,
            overwrite: amf_bool,
            deep: amf_bool,
        ) -> AMF_RESULT,
    >,
    pub CopyTo: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComputeDevice,
            pDest: *mut AMFPropertyStorage,
            deep: amf_bool,
        ) -> AMF_RESULT,
    >,
    pub AddObserver: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComputeDevice,
            pObserver: *mut AMFPropertyStorageObserver,
        ),
    >,
    pub RemoveObserver: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComputeDevice,
            pObserver: *mut AMFPropertyStorageObserver,
        ),
    >,
    pub GetNativePlatform: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFComputeDevice) -> *mut ::std::os::raw::c_void,
    >,
    pub GetNativeDeviceID: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFComputeDevice) -> *mut ::std::os::raw::c_void,
    >,
    pub GetNativeContext: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFComputeDevice) -> *mut ::std::os::raw::c_void,
    >,
    pub CreateCompute: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComputeDevice,
            reserved: *mut ::std::os::raw::c_void,
            ppCompute: *mut *mut AMFCompute,
        ) -> AMF_RESULT,
    >,
    pub CreateComputeEx: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComputeDevice,
            pCommandQueue: *mut ::std::os::raw::c_void,
            ppCompute: *mut *mut AMFCompute,
        ) -> AMF_RESULT,
    >,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFComputeDeviceVtbl"][::std::mem::size_of::<AMFComputeDeviceVtbl>() - 144usize];
    ["Alignment of AMFComputeDeviceVtbl"][::std::mem::align_of::<AMFComputeDeviceVtbl>() - 8usize];
    ["Offset of field: AMFComputeDeviceVtbl::Acquire"]
        [::std::mem::offset_of!(AMFComputeDeviceVtbl, Acquire) - 0usize];
    ["Offset of field: AMFComputeDeviceVtbl::Release"]
        [::std::mem::offset_of!(AMFComputeDeviceVtbl, Release) - 8usize];
    ["Offset of field: AMFComputeDeviceVtbl::QueryInterface"]
        [::std::mem::offset_of!(AMFComputeDeviceVtbl, QueryInterface) - 16usize];
    ["Offset of field: AMFComputeDeviceVtbl::SetProperty"]
        [::std::mem::offset_of!(AMFComputeDeviceVtbl, SetProperty) - 24usize];
    ["Offset of field: AMFComputeDeviceVtbl::GetProperty"]
        [::std::mem::offset_of!(AMFComputeDeviceVtbl, GetProperty) - 32usize];
    ["Offset of field: AMFComputeDeviceVtbl::HasProperty"]
        [::std::mem::offset_of!(AMFComputeDeviceVtbl, HasProperty) - 40usize];
    ["Offset of field: AMFComputeDeviceVtbl::GetPropertyCount"]
        [::std::mem::offset_of!(AMFComputeDeviceVtbl, GetPropertyCount) - 48usize];
    ["Offset of field: AMFComputeDeviceVtbl::GetPropertyAt"]
        [::std::mem::offset_of!(AMFComputeDeviceVtbl, GetPropertyAt) - 56usize];
    ["Offset of field: AMFComputeDeviceVtbl::Clear"]
        [::std::mem::offset_of!(AMFComputeDeviceVtbl, Clear) - 64usize];
    ["Offset of field: AMFComputeDeviceVtbl::AddTo"]
        [::std::mem::offset_of!(AMFComputeDeviceVtbl, AddTo) - 72usize];
    ["Offset of field: AMFComputeDeviceVtbl::CopyTo"]
        [::std::mem::offset_of!(AMFComputeDeviceVtbl, CopyTo) - 80usize];
    ["Offset of field: AMFComputeDeviceVtbl::AddObserver"]
        [::std::mem::offset_of!(AMFComputeDeviceVtbl, AddObserver) - 88usize];
    ["Offset of field: AMFComputeDeviceVtbl::RemoveObserver"]
        [::std::mem::offset_of!(AMFComputeDeviceVtbl, RemoveObserver) - 96usize];
    ["Offset of field: AMFComputeDeviceVtbl::GetNativePlatform"]
        [::std::mem::offset_of!(AMFComputeDeviceVtbl, GetNativePlatform) - 104usize];
    ["Offset of field: AMFComputeDeviceVtbl::GetNativeDeviceID"]
        [::std::mem::offset_of!(AMFComputeDeviceVtbl, GetNativeDeviceID) - 112usize];
    ["Offset of field: AMFComputeDeviceVtbl::GetNativeContext"]
        [::std::mem::offset_of!(AMFComputeDeviceVtbl, GetNativeContext) - 120usize];
    ["Offset of field: AMFComputeDeviceVtbl::CreateCompute"]
        [::std::mem::offset_of!(AMFComputeDeviceVtbl, CreateCompute) - 128usize];
    ["Offset of field: AMFComputeDeviceVtbl::CreateComputeEx"]
        [::std::mem::offset_of!(AMFComputeDeviceVtbl, CreateComputeEx) - 136usize];
};
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct AMFComputeDevice {
    pub pVtbl: *const AMFComputeDeviceVtbl,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFComputeDevice"][::std::mem::size_of::<AMFComputeDevice>() - 8usize];
    ["Alignment of AMFComputeDevice"][::std::mem::align_of::<AMFComputeDevice>() - 8usize];
    ["Offset of field: AMFComputeDevice::pVtbl"]
        [::std::mem::offset_of!(AMFComputeDevice, pVtbl) - 0usize];
};
impl Default for AMFComputeDevice {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFComputeFactoryVtbl {
    pub Acquire:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFComputeFactory) -> amf_long>,
    pub Release:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFComputeFactory) -> amf_long>,
    pub QueryInterface: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComputeFactory,
            interfaceID: *const AMFGuid,
            ppInterface: *mut *mut ::std::os::raw::c_void,
        ) -> AMF_RESULT,
    >,
    pub GetDeviceCount:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFComputeFactory) -> amf_int32>,
    pub GetDeviceAt: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComputeFactory,
            index: amf_int32,
            ppDevice: *mut *mut AMFComputeDevice,
        ) -> AMF_RESULT,
    >,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFComputeFactoryVtbl"][::std::mem::size_of::<AMFComputeFactoryVtbl>() - 40usize];
    ["Alignment of AMFComputeFactoryVtbl"]
        [::std::mem::align_of::<AMFComputeFactoryVtbl>() - 8usize];
    ["Offset of field: AMFComputeFactoryVtbl::Acquire"]
        [::std::mem::offset_of!(AMFComputeFactoryVtbl, Acquire) - 0usize];
    ["Offset of field: AMFComputeFactoryVtbl::Release"]
        [::std::mem::offset_of!(AMFComputeFactoryVtbl, Release) - 8usize];
    ["Offset of field: AMFComputeFactoryVtbl::QueryInterface"]
        [::std::mem::offset_of!(AMFComputeFactoryVtbl, QueryInterface) - 16usize];
    ["Offset of field: AMFComputeFactoryVtbl::GetDeviceCount"]
        [::std::mem::offset_of!(AMFComputeFactoryVtbl, GetDeviceCount) - 24usize];
    ["Offset of field: AMFComputeFactoryVtbl::GetDeviceAt"]
        [::std::mem::offset_of!(AMFComputeFactoryVtbl, GetDeviceAt) - 32usize];
};
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct AMFComputeFactory {
    pub pVtbl: *const AMFComputeFactoryVtbl,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFComputeFactory"][::std::mem::size_of::<AMFComputeFactory>() - 8usize];
    ["Alignment of AMFComputeFactory"][::std::mem::align_of::<AMFComputeFactory>() - 8usize];
    ["Offset of field: AMFComputeFactory::pVtbl"]
        [::std::mem::offset_of!(AMFComputeFactory, pVtbl) - 0usize];
};
impl Default for AMFComputeFactory {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFContextVtbl {
    pub Acquire: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFContext) -> amf_long>,
    pub Release: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFContext) -> amf_long>,
    pub QueryInterface: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFContext,
            interfaceID: *const AMFGuid,
            ppInterface: *mut *mut ::std::os::raw::c_void,
        ) -> AMF_RESULT,
    >,
    pub SetProperty: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFContext,
            name: *const wchar_t,
            value: AMFVariantStruct,
        ) -> AMF_RESULT,
    >,
    pub GetProperty: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFContext,
            name: *const wchar_t,
            pValue: *mut AMFVariantStruct,
        ) -> AMF_RESULT,
    >,
    pub HasProperty: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFContext, name: *const wchar_t) -> amf_bool,
    >,
    pub GetPropertyCount:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFContext) -> amf_size>,
    pub GetPropertyAt: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFContext,
            index: amf_size,
            name: *mut wchar_t,
            nameSize: amf_size,
            pValue: *mut AMFVariantStruct,
        ) -> AMF_RESULT,
    >,
    pub Clear: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFContext) -> AMF_RESULT>,
    pub AddTo: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFContext,
            pDest: *mut AMFPropertyStorage,
            overwrite: amf_bool,
            deep: amf_bool,
        ) -> AMF_RESULT,
    >,
    pub CopyTo: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFContext,
            pDest: *mut AMFPropertyStorage,
            deep: amf_bool,
        ) -> AMF_RESULT,
    >,
    pub AddObserver: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFContext, pObserver: *mut AMFPropertyStorageObserver),
    >,
    pub RemoveObserver: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFContext, pObserver: *mut AMFPropertyStorageObserver),
    >,
    pub Terminate:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFContext) -> AMF_RESULT>,
    pub InitDX9: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFContext,
            pDX9Device: *mut ::std::os::raw::c_void,
        ) -> AMF_RESULT,
    >,
    pub GetDX9Device: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFContext,
            dxVersionRequired: AMF_DX_VERSION,
        ) -> *mut ::std::os::raw::c_void,
    >,
    pub LockDX9: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFContext) -> AMF_RESULT>,
    pub UnlockDX9:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFContext) -> AMF_RESULT>,
    pub InitDX11: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFContext,
            pDX11Device: *mut ::std::os::raw::c_void,
            dxVersionRequired: AMF_DX_VERSION,
        ) -> AMF_RESULT,
    >,
    pub GetDX11Device: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFContext,
            dxVersionRequired: AMF_DX_VERSION,
        ) -> *mut ::std::os::raw::c_void,
    >,
    pub LockDX11: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFContext) -> AMF_RESULT>,
    pub UnlockDX11:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFContext) -> AMF_RESULT>,
    pub InitOpenCL: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFContext,
            pCommandQueue: *mut ::std::os::raw::c_void,
        ) -> AMF_RESULT,
    >,
    pub GetOpenCLContext: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFContext) -> *mut ::std::os::raw::c_void,
    >,
    pub GetOpenCLCommandQueue: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFContext) -> *mut ::std::os::raw::c_void,
    >,
    pub GetOpenCLDeviceID: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFContext) -> *mut ::std::os::raw::c_void,
    >,
    pub GetOpenCLComputeFactory: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFContext,
            ppFactory: *mut *mut AMFComputeFactory,
        ) -> AMF_RESULT,
    >,
    pub InitOpenCLEx: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFContext, pDevice: *mut AMFComputeDevice) -> AMF_RESULT,
    >,
    pub LockOpenCL:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFContext) -> AMF_RESULT>,
    pub UnlockOpenCL:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFContext) -> AMF_RESULT>,
    pub InitOpenGL: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFContext,
            hOpenGLContext: amf_handle,
            hWindow: amf_handle,
            hDC: amf_handle,
        ) -> AMF_RESULT,
    >,
    pub GetOpenGLContext:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFContext) -> amf_handle>,
    pub GetOpenGLDrawable:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFContext) -> amf_handle>,
    pub LockOpenGL:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFContext) -> AMF_RESULT>,
    pub UnlockOpenGL:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFContext) -> AMF_RESULT>,
    pub InitXV: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFContext,
            pXVDevice: *mut ::std::os::raw::c_void,
        ) -> AMF_RESULT,
    >,
    pub GetXVDevice: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFContext) -> *mut ::std::os::raw::c_void,
    >,
    pub LockXV: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFContext) -> AMF_RESULT>,
    pub UnlockXV: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFContext) -> AMF_RESULT>,
    pub InitGralloc: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFContext,
            pGrallocDevice: *mut ::std::os::raw::c_void,
        ) -> AMF_RESULT,
    >,
    pub GetGrallocDevice: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFContext) -> *mut ::std::os::raw::c_void,
    >,
    pub LockGralloc:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFContext) -> AMF_RESULT>,
    pub UnlockGralloc:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFContext) -> AMF_RESULT>,
    pub AllocBuffer: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFContext,
            type_: AMF_MEMORY_TYPE,
            size: amf_size,
            ppBuffer: *mut *mut AMFBuffer,
        ) -> AMF_RESULT,
    >,
    pub AllocSurface: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFContext,
            type_: AMF_MEMORY_TYPE,
            format: AMF_SURFACE_FORMAT,
            width: amf_int32,
            height: amf_int32,
            ppSurface: *mut *mut AMFSurface,
        ) -> AMF_RESULT,
    >,
    pub AllocAudioBuffer: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFContext,
            type_: AMF_MEMORY_TYPE,
            format: AMF_AUDIO_FORMAT,
            samples: amf_int32,
            sampleRate: amf_int32,
            channels: amf_int32,
            ppAudioBuffer: *mut *mut AMFAudioBuffer,
        ) -> AMF_RESULT,
    >,
    pub CreateBufferFromHostNative: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFContext,
            pHostBuffer: *mut ::std::os::raw::c_void,
            size: amf_size,
            ppBuffer: *mut *mut AMFBuffer,
            pObserver: *mut AMFBufferObserver,
        ) -> AMF_RESULT,
    >,
    pub CreateSurfaceFromHostNative: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFContext,
            format: AMF_SURFACE_FORMAT,
            width: amf_int32,
            height: amf_int32,
            hPitch: amf_int32,
            vPitch: amf_int32,
            pData: *mut ::std::os::raw::c_void,
            ppSurface: *mut *mut AMFSurface,
            pObserver: *mut AMFSurfaceObserver,
        ) -> AMF_RESULT,
    >,
    pub CreateSurfaceFromDX9Native: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFContext,
            pDX9Surface: *mut ::std::os::raw::c_void,
            ppSurface: *mut *mut AMFSurface,
            pObserver: *mut AMFSurfaceObserver,
        ) -> AMF_RESULT,
    >,
    pub CreateSurfaceFromDX11Native: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFContext,
            pDX11Surface: *mut ::std::os::raw::c_void,
            ppSurface: *mut *mut AMFSurface,
            pObserver: *mut AMFSurfaceObserver,
        ) -> AMF_RESULT,
    >,
    pub CreateSurfaceFromOpenGLNative: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFContext,
            format: AMF_SURFACE_FORMAT,
            hGLTextureID: amf_handle,
            ppSurface: *mut *mut AMFSurface,
            pObserver: *mut AMFSurfaceObserver,
        ) -> AMF_RESULT,
    >,
    pub CreateSurfaceFromGrallocNative: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFContext,
            hGrallocSurface: amf_handle,
            ppSurface: *mut *mut AMFSurface,
            pObserver: *mut AMFSurfaceObserver,
        ) -> AMF_RESULT,
    >,
    pub CreateSurfaceFromOpenCLNative: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFContext,
            format: AMF_SURFACE_FORMAT,
            width: amf_int32,
            height: amf_int32,
            pClPlanes: *mut *mut ::std::os::raw::c_void,
            ppSurface: *mut *mut AMFSurface,
            pObserver: *mut AMFSurfaceObserver,
        ) -> AMF_RESULT,
    >,
    pub CreateBufferFromOpenCLNative: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFContext,
            pCLBuffer: *mut ::std::os::raw::c_void,
            size: amf_size,
            ppBuffer: *mut *mut AMFBuffer,
        ) -> AMF_RESULT,
    >,
    pub GetCompute: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFContext,
            eMemType: AMF_MEMORY_TYPE,
            ppCompute: *mut *mut AMFCompute,
        ) -> AMF_RESULT,
    >,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFContextVtbl"][::std::mem::size_of::<AMFContextVtbl>() - 440usize];
    ["Alignment of AMFContextVtbl"][::std::mem::align_of::<AMFContextVtbl>() - 8usize];
    ["Offset of field: AMFContextVtbl::Acquire"]
        [::std::mem::offset_of!(AMFContextVtbl, Acquire) - 0usize];
    ["Offset of field: AMFContextVtbl::Release"]
        [::std::mem::offset_of!(AMFContextVtbl, Release) - 8usize];
    ["Offset of field: AMFContextVtbl::QueryInterface"]
        [::std::mem::offset_of!(AMFContextVtbl, QueryInterface) - 16usize];
    ["Offset of field: AMFContextVtbl::SetProperty"]
        [::std::mem::offset_of!(AMFContextVtbl, SetProperty) - 24usize];
    ["Offset of field: AMFContextVtbl::GetProperty"]
        [::std::mem::offset_of!(AMFContextVtbl, GetProperty) - 32usize];
    ["Offset of field: AMFContextVtbl::HasProperty"]
        [::std::mem::offset_of!(AMFContextVtbl, HasProperty) - 40usize];
    ["Offset of field: AMFContextVtbl::GetPropertyCount"]
        [::std::mem::offset_of!(AMFContextVtbl, GetPropertyCount) - 48usize];
    ["Offset of field: AMFContextVtbl::GetPropertyAt"]
        [::std::mem::offset_of!(AMFContextVtbl, GetPropertyAt) - 56usize];
    ["Offset of field: AMFContextVtbl::Clear"]
        [::std::mem::offset_of!(AMFContextVtbl, Clear) - 64usize];
    ["Offset of field: AMFContextVtbl::AddTo"]
        [::std::mem::offset_of!(AMFContextVtbl, AddTo) - 72usize];
    ["Offset of field: AMFContextVtbl::CopyTo"]
        [::std::mem::offset_of!(AMFContextVtbl, CopyTo) - 80usize];
    ["Offset of field: AMFContextVtbl::AddObserver"]
        [::std::mem::offset_of!(AMFContextVtbl, AddObserver) - 88usize];
    ["Offset of field: AMFContextVtbl::RemoveObserver"]
        [::std::mem::offset_of!(AMFContextVtbl, RemoveObserver) - 96usize];
    ["Offset of field: AMFContextVtbl::Terminate"]
        [::std::mem::offset_of!(AMFContextVtbl, Terminate) - 104usize];
    ["Offset of field: AMFContextVtbl::InitDX9"]
        [::std::mem::offset_of!(AMFContextVtbl, InitDX9) - 112usize];
    ["Offset of field: AMFContextVtbl::GetDX9Device"]
        [::std::mem::offset_of!(AMFContextVtbl, GetDX9Device) - 120usize];
    ["Offset of field: AMFContextVtbl::LockDX9"]
        [::std::mem::offset_of!(AMFContextVtbl, LockDX9) - 128usize];
    ["Offset of field: AMFContextVtbl::UnlockDX9"]
        [::std::mem::offset_of!(AMFContextVtbl, UnlockDX9) - 136usize];
    ["Offset of field: AMFContextVtbl::InitDX11"]
        [::std::mem::offset_of!(AMFContextVtbl, InitDX11) - 144usize];
    ["Offset of field: AMFContextVtbl::GetDX11Device"]
        [::std::mem::offset_of!(AMFContextVtbl, GetDX11Device) - 152usize];
    ["Offset of field: AMFContextVtbl::LockDX11"]
        [::std::mem::offset_of!(AMFContextVtbl, LockDX11) - 160usize];
    ["Offset of field: AMFContextVtbl::UnlockDX11"]
        [::std::mem::offset_of!(AMFContextVtbl, UnlockDX11) - 168usize];
    ["Offset of field: AMFContextVtbl::InitOpenCL"]
        [::std::mem::offset_of!(AMFContextVtbl, InitOpenCL) - 176usize];
    ["Offset of field: AMFContextVtbl::GetOpenCLContext"]
        [::std::mem::offset_of!(AMFContextVtbl, GetOpenCLContext) - 184usize];
    ["Offset of field: AMFContextVtbl::GetOpenCLCommandQueue"]
        [::std::mem::offset_of!(AMFContextVtbl, GetOpenCLCommandQueue) - 192usize];
    ["Offset of field: AMFContextVtbl::GetOpenCLDeviceID"]
        [::std::mem::offset_of!(AMFContextVtbl, GetOpenCLDeviceID) - 200usize];
    ["Offset of field: AMFContextVtbl::GetOpenCLComputeFactory"]
        [::std::mem::offset_of!(AMFContextVtbl, GetOpenCLComputeFactory) - 208usize];
    ["Offset of field: AMFContextVtbl::InitOpenCLEx"]
        [::std::mem::offset_of!(AMFContextVtbl, InitOpenCLEx) - 216usize];
    ["Offset of field: AMFContextVtbl::LockOpenCL"]
        [::std::mem::offset_of!(AMFContextVtbl, LockOpenCL) - 224usize];
    ["Offset of field: AMFContextVtbl::UnlockOpenCL"]
        [::std::mem::offset_of!(AMFContextVtbl, UnlockOpenCL) - 232usize];
    ["Offset of field: AMFContextVtbl::InitOpenGL"]
        [::std::mem::offset_of!(AMFContextVtbl, InitOpenGL) - 240usize];
    ["Offset of field: AMFContextVtbl::GetOpenGLContext"]
        [::std::mem::offset_of!(AMFContextVtbl, GetOpenGLContext) - 248usize];
    ["Offset of field: AMFContextVtbl::GetOpenGLDrawable"]
        [::std::mem::offset_of!(AMFContextVtbl, GetOpenGLDrawable) - 256usize];
    ["Offset of field: AMFContextVtbl::LockOpenGL"]
        [::std::mem::offset_of!(AMFContextVtbl, LockOpenGL) - 264usize];
    ["Offset of field: AMFContextVtbl::UnlockOpenGL"]
        [::std::mem::offset_of!(AMFContextVtbl, UnlockOpenGL) - 272usize];
    ["Offset of field: AMFContextVtbl::InitXV"]
        [::std::mem::offset_of!(AMFContextVtbl, InitXV) - 280usize];
    ["Offset of field: AMFContextVtbl::GetXVDevice"]
        [::std::mem::offset_of!(AMFContextVtbl, GetXVDevice) - 288usize];
    ["Offset of field: AMFContextVtbl::LockXV"]
        [::std::mem::offset_of!(AMFContextVtbl, LockXV) - 296usize];
    ["Offset of field: AMFContextVtbl::UnlockXV"]
        [::std::mem::offset_of!(AMFContextVtbl, UnlockXV) - 304usize];
    ["Offset of field: AMFContextVtbl::InitGralloc"]
        [::std::mem::offset_of!(AMFContextVtbl, InitGralloc) - 312usize];
    ["Offset of field: AMFContextVtbl::GetGrallocDevice"]
        [::std::mem::offset_of!(AMFContextVtbl, GetGrallocDevice) - 320usize];
    ["Offset of field: AMFContextVtbl::LockGralloc"]
        [::std::mem::offset_of!(AMFContextVtbl, LockGralloc) - 328usize];
    ["Offset of field: AMFContextVtbl::UnlockGralloc"]
        [::std::mem::offset_of!(AMFContextVtbl, UnlockGralloc) - 336usize];
    ["Offset of field: AMFContextVtbl::AllocBuffer"]
        [::std::mem::offset_of!(AMFContextVtbl, AllocBuffer) - 344usize];
    ["Offset of field: AMFContextVtbl::AllocSurface"]
        [::std::mem::offset_of!(AMFContextVtbl, AllocSurface) - 352usize];
    ["Offset of field: AMFContextVtbl::AllocAudioBuffer"]
        [::std::mem::offset_of!(AMFContextVtbl, AllocAudioBuffer) - 360usize];
    ["Offset of field: AMFContextVtbl::CreateBufferFromHostNative"]
        [::std::mem::offset_of!(AMFContextVtbl, CreateBufferFromHostNative) - 368usize];
    ["Offset of field: AMFContextVtbl::CreateSurfaceFromHostNative"]
        [::std::mem::offset_of!(AMFContextVtbl, CreateSurfaceFromHostNative) - 376usize];
    ["Offset of field: AMFContextVtbl::CreateSurfaceFromDX9Native"]
        [::std::mem::offset_of!(AMFContextVtbl, CreateSurfaceFromDX9Native) - 384usize];
    ["Offset of field: AMFContextVtbl::CreateSurfaceFromDX11Native"]
        [::std::mem::offset_of!(AMFContextVtbl, CreateSurfaceFromDX11Native) - 392usize];
    ["Offset of field: AMFContextVtbl::CreateSurfaceFromOpenGLNative"]
        [::std::mem::offset_of!(AMFContextVtbl, CreateSurfaceFromOpenGLNative) - 400usize];
    ["Offset of field: AMFContextVtbl::CreateSurfaceFromGrallocNative"]
        [::std::mem::offset_of!(AMFContextVtbl, CreateSurfaceFromGrallocNative) - 408usize];
    ["Offset of field: AMFContextVtbl::CreateSurfaceFromOpenCLNative"]
        [::std::mem::offset_of!(AMFContextVtbl, CreateSurfaceFromOpenCLNative) - 416usize];
    ["Offset of field: AMFContextVtbl::CreateBufferFromOpenCLNative"]
        [::std::mem::offset_of!(AMFContextVtbl, CreateBufferFromOpenCLNative) - 424usize];
    ["Offset of field: AMFContextVtbl::GetCompute"]
        [::std::mem::offset_of!(AMFContextVtbl, GetCompute) - 432usize];
};
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct AMFContext {
    pub pVtbl: *const AMFContextVtbl,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFContext"][::std::mem::size_of::<AMFContext>() - 8usize];
    ["Alignment of AMFContext"][::std::mem::align_of::<AMFContext>() - 8usize];
    ["Offset of field: AMFContext::pVtbl"][::std::mem::offset_of!(AMFContext, pVtbl) - 0usize];
};
impl Default for AMFContext {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFDebugVtbl {
    pub EnablePerformanceMonitor:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFDebug, enable: amf_bool)>,
    pub PerformanceMonitorEnabled:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFDebug) -> amf_bool>,
    pub AssertsEnable:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFDebug, enable: amf_bool)>,
    pub AssertsEnabled:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFDebug) -> amf_bool>,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFDebugVtbl"][::std::mem::size_of::<AMFDebugVtbl>() - 32usize];
    ["Alignment of AMFDebugVtbl"][::std::mem::align_of::<AMFDebugVtbl>() - 8usize];
    ["Offset of field: AMFDebugVtbl::EnablePerformanceMonitor"]
        [::std::mem::offset_of!(AMFDebugVtbl, EnablePerformanceMonitor) - 0usize];
    ["Offset of field: AMFDebugVtbl::PerformanceMonitorEnabled"]
        [::std::mem::offset_of!(AMFDebugVtbl, PerformanceMonitorEnabled) - 8usize];
    ["Offset of field: AMFDebugVtbl::AssertsEnable"]
        [::std::mem::offset_of!(AMFDebugVtbl, AssertsEnable) - 16usize];
    ["Offset of field: AMFDebugVtbl::AssertsEnabled"]
        [::std::mem::offset_of!(AMFDebugVtbl, AssertsEnabled) - 24usize];
};
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct AMFDebug {
    pub pVtbl: *const AMFDebugVtbl,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFDebug"][::std::mem::size_of::<AMFDebug>() - 8usize];
    ["Alignment of AMFDebug"][::std::mem::align_of::<AMFDebug>() - 8usize];
    ["Offset of field: AMFDebug::pVtbl"][::std::mem::offset_of!(AMFDebug, pVtbl) - 0usize];
};
impl Default for AMFDebug {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFTraceWriterVtbl {
    pub Write: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFTraceWriter,
            scope: *const wchar_t,
            message: *const wchar_t,
        ),
    >,
    pub Flush: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFTraceWriter)>,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFTraceWriterVtbl"][::std::mem::size_of::<AMFTraceWriterVtbl>() - 16usize];
    ["Alignment of AMFTraceWriterVtbl"][::std::mem::align_of::<AMFTraceWriterVtbl>() - 8usize];
    ["Offset of field: AMFTraceWriterVtbl::Write"]
        [::std::mem::offset_of!(AMFTraceWriterVtbl, Write) - 0usize];
    ["Offset of field: AMFTraceWriterVtbl::Flush"]
        [::std::mem::offset_of!(AMFTraceWriterVtbl, Flush) - 8usize];
};
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct AMFTraceWriter {
    pub pVtbl: *const AMFTraceWriterVtbl,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFTraceWriter"][::std::mem::size_of::<AMFTraceWriter>() - 8usize];
    ["Alignment of AMFTraceWriter"][::std::mem::align_of::<AMFTraceWriter>() - 8usize];
    ["Offset of field: AMFTraceWriter::pVtbl"]
        [::std::mem::offset_of!(AMFTraceWriter, pVtbl) - 0usize];
};
impl Default for AMFTraceWriter {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFTraceVtbl {
    pub TraceW: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFTrace,
            src_path: *const wchar_t,
            line: amf_int32,
            level: amf_int32,
            scope: *const wchar_t,
            countArgs: amf_int32,
            format: *const wchar_t,
            ...
        ),
    >,
    pub Trace: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFTrace,
            src_path: *const wchar_t,
            line: amf_int32,
            level: amf_int32,
            scope: *const wchar_t,
            message: *const wchar_t,
            pArglist: *mut va_list,
        ),
    >,
    pub SetGlobalLevel: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFTrace, level: amf_int32) -> amf_int32,
    >,
    pub GetGlobalLevel:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFTrace) -> amf_int32>,
    pub EnableWriter: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFTrace,
            writerID: *const wchar_t,
            enable: amf_bool,
        ) -> amf_bool,
    >,
    pub WriterEnabled: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFTrace, writerID: *const wchar_t) -> amf_bool,
    >,
    pub TraceEnableAsync: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFTrace, enable: amf_bool) -> AMF_RESULT,
    >,
    pub TraceFlush: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFTrace) -> AMF_RESULT>,
    pub SetPath: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFTrace, path: *const wchar_t) -> AMF_RESULT,
    >,
    pub GetPath: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFTrace,
            path: *mut wchar_t,
            pSize: *mut amf_size,
        ) -> AMF_RESULT,
    >,
    pub SetWriterLevel: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFTrace,
            writerID: *const wchar_t,
            level: amf_int32,
        ) -> amf_int32,
    >,
    pub GetWriterLevel: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFTrace, writerID: *const wchar_t) -> amf_int32,
    >,
    pub SetWriterLevelForScope: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFTrace,
            writerID: *const wchar_t,
            scope: *const wchar_t,
            level: amf_int32,
        ) -> amf_int32,
    >,
    pub GetWriterLevelForScope: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFTrace,
            writerID: *const wchar_t,
            scope: *const wchar_t,
        ) -> amf_int32,
    >,
    pub GetIndentation:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFTrace) -> amf_int32>,
    pub Indent:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFTrace, addIndent: amf_int32)>,
    pub RegisterWriter: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFTrace,
            writerID: *const wchar_t,
            pWriter: *mut AMFTraceWriter,
            enable: amf_bool,
        ),
    >,
    pub UnregisterWriter:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFTrace, writerID: *const wchar_t)>,
    pub GetResultText: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFTrace, res: AMF_RESULT) -> *const wchar_t,
    >,
    pub SurfaceGetFormatName: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFTrace,
            eSurfaceFormat: AMF_SURFACE_FORMAT,
        ) -> *const wchar_t,
    >,
    pub SurfaceGetFormatByName: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFTrace, name: *const wchar_t) -> AMF_SURFACE_FORMAT,
    >,
    pub GetMemoryTypeName: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFTrace, memoryType: AMF_MEMORY_TYPE) -> *const wchar_t,
    >,
    pub GetMemoryTypeByName: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFTrace, name: *const wchar_t) -> AMF_MEMORY_TYPE,
    >,
    pub GetSampleFormatName: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFTrace, eFormat: AMF_AUDIO_FORMAT) -> *const wchar_t,
    >,
    pub GetSampleFormatByName: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFTrace, name: *const wchar_t) -> AMF_AUDIO_FORMAT,
    >,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFTraceVtbl"][::std::mem::size_of::<AMFTraceVtbl>() - 200usize];
    ["Alignment of AMFTraceVtbl"][::std::mem::align_of::<AMFTraceVtbl>() - 8usize];
    ["Offset of field: AMFTraceVtbl::TraceW"]
        [::std::mem::offset_of!(AMFTraceVtbl, TraceW) - 0usize];
    ["Offset of field: AMFTraceVtbl::Trace"][::std::mem::offset_of!(AMFTraceVtbl, Trace) - 8usize];
    ["Offset of field: AMFTraceVtbl::SetGlobalLevel"]
        [::std::mem::offset_of!(AMFTraceVtbl, SetGlobalLevel) - 16usize];
    ["Offset of field: AMFTraceVtbl::GetGlobalLevel"]
        [::std::mem::offset_of!(AMFTraceVtbl, GetGlobalLevel) - 24usize];
    ["Offset of field: AMFTraceVtbl::EnableWriter"]
        [::std::mem::offset_of!(AMFTraceVtbl, EnableWriter) - 32usize];
    ["Offset of field: AMFTraceVtbl::WriterEnabled"]
        [::std::mem::offset_of!(AMFTraceVtbl, WriterEnabled) - 40usize];
    ["Offset of field: AMFTraceVtbl::TraceEnableAsync"]
        [::std::mem::offset_of!(AMFTraceVtbl, TraceEnableAsync) - 48usize];
    ["Offset of field: AMFTraceVtbl::TraceFlush"]
        [::std::mem::offset_of!(AMFTraceVtbl, TraceFlush) - 56usize];
    ["Offset of field: AMFTraceVtbl::SetPath"]
        [::std::mem::offset_of!(AMFTraceVtbl, SetPath) - 64usize];
    ["Offset of field: AMFTraceVtbl::GetPath"]
        [::std::mem::offset_of!(AMFTraceVtbl, GetPath) - 72usize];
    ["Offset of field: AMFTraceVtbl::SetWriterLevel"]
        [::std::mem::offset_of!(AMFTraceVtbl, SetWriterLevel) - 80usize];
    ["Offset of field: AMFTraceVtbl::GetWriterLevel"]
        [::std::mem::offset_of!(AMFTraceVtbl, GetWriterLevel) - 88usize];
    ["Offset of field: AMFTraceVtbl::SetWriterLevelForScope"]
        [::std::mem::offset_of!(AMFTraceVtbl, SetWriterLevelForScope) - 96usize];
    ["Offset of field: AMFTraceVtbl::GetWriterLevelForScope"]
        [::std::mem::offset_of!(AMFTraceVtbl, GetWriterLevelForScope) - 104usize];
    ["Offset of field: AMFTraceVtbl::GetIndentation"]
        [::std::mem::offset_of!(AMFTraceVtbl, GetIndentation) - 112usize];
    ["Offset of field: AMFTraceVtbl::Indent"]
        [::std::mem::offset_of!(AMFTraceVtbl, Indent) - 120usize];
    ["Offset of field: AMFTraceVtbl::RegisterWriter"]
        [::std::mem::offset_of!(AMFTraceVtbl, RegisterWriter) - 128usize];
    ["Offset of field: AMFTraceVtbl::UnregisterWriter"]
        [::std::mem::offset_of!(AMFTraceVtbl, UnregisterWriter) - 136usize];
    ["Offset of field: AMFTraceVtbl::GetResultText"]
        [::std::mem::offset_of!(AMFTraceVtbl, GetResultText) - 144usize];
    ["Offset of field: AMFTraceVtbl::SurfaceGetFormatName"]
        [::std::mem::offset_of!(AMFTraceVtbl, SurfaceGetFormatName) - 152usize];
    ["Offset of field: AMFTraceVtbl::SurfaceGetFormatByName"]
        [::std::mem::offset_of!(AMFTraceVtbl, SurfaceGetFormatByName) - 160usize];
    ["Offset of field: AMFTraceVtbl::GetMemoryTypeName"]
        [::std::mem::offset_of!(AMFTraceVtbl, GetMemoryTypeName) - 168usize];
    ["Offset of field: AMFTraceVtbl::GetMemoryTypeByName"]
        [::std::mem::offset_of!(AMFTraceVtbl, GetMemoryTypeByName) - 176usize];
    ["Offset of field: AMFTraceVtbl::GetSampleFormatName"]
        [::std::mem::offset_of!(AMFTraceVtbl, GetSampleFormatName) - 184usize];
    ["Offset of field: AMFTraceVtbl::GetSampleFormatByName"]
        [::std::mem::offset_of!(AMFTraceVtbl, GetSampleFormatByName) - 192usize];
};
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct AMFTrace {
    pub pVtbl: *const AMFTraceVtbl,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFTrace"][::std::mem::size_of::<AMFTrace>() - 8usize];
    ["Alignment of AMFTrace"][::std::mem::align_of::<AMFTrace>() - 8usize];
    ["Offset of field: AMFTrace::pVtbl"][::std::mem::offset_of!(AMFTrace, pVtbl) - 0usize];
};
impl Default for AMFTrace {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub const AMF_PROPERTY_ACCESS_PRIVATE: AMF_PROPERTY_ACCESS_TYPE = 0;
pub const AMF_PROPERTY_ACCESS_READ: AMF_PROPERTY_ACCESS_TYPE = 1;
pub const AMF_PROPERTY_ACCESS_WRITE: AMF_PROPERTY_ACCESS_TYPE = 2;
pub const AMF_PROPERTY_ACCESS_READ_WRITE: AMF_PROPERTY_ACCESS_TYPE = 3;
pub const AMF_PROPERTY_ACCESS_WRITE_RUNTIME: AMF_PROPERTY_ACCESS_TYPE = 4;
pub const AMF_PROPERTY_ACCESS_FULL: AMF_PROPERTY_ACCESS_TYPE = 255;
pub const AMF_PROPERTY_ACCESS_NON_PERSISTANT: AMF_PROPERTY_ACCESS_TYPE = 16384;
pub const AMF_PROPERTY_ACCESS_NON_PERSISTANT_READ: AMF_PROPERTY_ACCESS_TYPE = 16385;
pub const AMF_PROPERTY_ACCESS_NON_PERSISTANT_READ_WRITE: AMF_PROPERTY_ACCESS_TYPE = 16387;
pub const AMF_PROPERTY_ACCESS_NON_PERSISTANT_FULL: AMF_PROPERTY_ACCESS_TYPE = 16639;
pub const AMF_PROPERTY_ACCESS_INVALID: AMF_PROPERTY_ACCESS_TYPE = 32768;
pub type AMF_PROPERTY_ACCESS_TYPE = ::std::os::raw::c_uint;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct AMFEnumDescriptionEntry {
    pub value: amf_int,
    pub name: *const wchar_t,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFEnumDescriptionEntry"][::std::mem::size_of::<AMFEnumDescriptionEntry>() - 16usize];
    ["Alignment of AMFEnumDescriptionEntry"]
        [::std::mem::align_of::<AMFEnumDescriptionEntry>() - 8usize];
    ["Offset of field: AMFEnumDescriptionEntry::value"]
        [::std::mem::offset_of!(AMFEnumDescriptionEntry, value) - 0usize];
    ["Offset of field: AMFEnumDescriptionEntry::name"]
        [::std::mem::offset_of!(AMFEnumDescriptionEntry, name) - 8usize];
};
impl Default for AMFEnumDescriptionEntry {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type AMF_PROPERTY_CONTENT_TYPE = amf_uint32;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AMFPropertyInfo {
    pub reserved: *mut ::std::os::raw::c_void,
    pub name: *const wchar_t,
    pub desc: *const wchar_t,
    pub type_: AMF_VARIANT_TYPE,
    pub contentType: AMF_PROPERTY_CONTENT_TYPE,
    pub defaultValue: AMFVariantStruct,
    pub minValue: AMFVariantStruct,
    pub maxValue: AMFVariantStruct,
    pub accessType: AMF_PROPERTY_ACCESS_TYPE,
    pub pEnumDescription: *const AMFEnumDescriptionEntry,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFPropertyInfo"][::std::mem::size_of::<AMFPropertyInfo>() - 120usize];
    ["Alignment of AMFPropertyInfo"][::std::mem::align_of::<AMFPropertyInfo>() - 8usize];
    ["Offset of field: AMFPropertyInfo::reserved"]
        [::std::mem::offset_of!(AMFPropertyInfo, reserved) - 0usize];
    ["Offset of field: AMFPropertyInfo::name"]
        [::std::mem::offset_of!(AMFPropertyInfo, name) - 8usize];
    ["Offset of field: AMFPropertyInfo::desc"]
        [::std::mem::offset_of!(AMFPropertyInfo, desc) - 16usize];
    ["Offset of field: AMFPropertyInfo::type_"]
        [::std::mem::offset_of!(AMFPropertyInfo, type_) - 24usize];
    ["Offset of field: AMFPropertyInfo::contentType"]
        [::std::mem::offset_of!(AMFPropertyInfo, contentType) - 28usize];
    ["Offset of field: AMFPropertyInfo::defaultValue"]
        [::std::mem::offset_of!(AMFPropertyInfo, defaultValue) - 32usize];
    ["Offset of field: AMFPropertyInfo::minValue"]
        [::std::mem::offset_of!(AMFPropertyInfo, minValue) - 56usize];
    ["Offset of field: AMFPropertyInfo::maxValue"]
        [::std::mem::offset_of!(AMFPropertyInfo, maxValue) - 80usize];
    ["Offset of field: AMFPropertyInfo::accessType"]
        [::std::mem::offset_of!(AMFPropertyInfo, accessType) - 104usize];
    ["Offset of field: AMFPropertyInfo::pEnumDescription"]
        [::std::mem::offset_of!(AMFPropertyInfo, pEnumDescription) - 112usize];
};
impl Default for AMFPropertyInfo {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub const AMF_ACCEL_NOT_SUPPORTED: AMF_ACCELERATION_TYPE = -1;
pub const AMF_ACCEL_HARDWARE: AMF_ACCELERATION_TYPE = 0;
pub const AMF_ACCEL_GPU: AMF_ACCELERATION_TYPE = 1;
pub const AMF_ACCEL_SOFTWARE: AMF_ACCELERATION_TYPE = 2;
pub type AMF_ACCELERATION_TYPE = ::std::os::raw::c_int;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFIOCapsVtbl {
    pub Acquire: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFIOCaps) -> amf_long>,
    pub Release: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFIOCaps) -> amf_long>,
    pub QueryInterface: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFIOCaps,
            interfaceID: *const AMFGuid,
            ppInterface: *mut *mut ::std::os::raw::c_void,
        ) -> AMF_RESULT,
    >,
    pub GetWidthRange: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFIOCaps,
            minWidth: *mut amf_int32,
            maxWidth: *mut amf_int32,
        ),
    >,
    pub GetHeightRange: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFIOCaps,
            minHeight: *mut amf_int32,
            maxHeight: *mut amf_int32,
        ),
    >,
    pub GetVertAlign:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFIOCaps) -> amf_int32>,
    pub GetNumOfFormats:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFIOCaps) -> amf_int32>,
    pub GetFormatAt: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFIOCaps,
            index: amf_int32,
            format: *mut AMF_SURFACE_FORMAT,
            native: *mut amf_bool,
        ) -> AMF_RESULT,
    >,
    pub GetNumOfMemoryTypes:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFIOCaps) -> amf_int32>,
    pub GetMemoryTypeAt: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFIOCaps,
            index: amf_int32,
            memType: *mut AMF_MEMORY_TYPE,
            native: *mut amf_bool,
        ) -> AMF_RESULT,
    >,
    pub IsInterlacedSupported:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFIOCaps) -> amf_bool>,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFIOCapsVtbl"][::std::mem::size_of::<AMFIOCapsVtbl>() - 88usize];
    ["Alignment of AMFIOCapsVtbl"][::std::mem::align_of::<AMFIOCapsVtbl>() - 8usize];
    ["Offset of field: AMFIOCapsVtbl::Acquire"]
        [::std::mem::offset_of!(AMFIOCapsVtbl, Acquire) - 0usize];
    ["Offset of field: AMFIOCapsVtbl::Release"]
        [::std::mem::offset_of!(AMFIOCapsVtbl, Release) - 8usize];
    ["Offset of field: AMFIOCapsVtbl::QueryInterface"]
        [::std::mem::offset_of!(AMFIOCapsVtbl, QueryInterface) - 16usize];
    ["Offset of field: AMFIOCapsVtbl::GetWidthRange"]
        [::std::mem::offset_of!(AMFIOCapsVtbl, GetWidthRange) - 24usize];
    ["Offset of field: AMFIOCapsVtbl::GetHeightRange"]
        [::std::mem::offset_of!(AMFIOCapsVtbl, GetHeightRange) - 32usize];
    ["Offset of field: AMFIOCapsVtbl::GetVertAlign"]
        [::std::mem::offset_of!(AMFIOCapsVtbl, GetVertAlign) - 40usize];
    ["Offset of field: AMFIOCapsVtbl::GetNumOfFormats"]
        [::std::mem::offset_of!(AMFIOCapsVtbl, GetNumOfFormats) - 48usize];
    ["Offset of field: AMFIOCapsVtbl::GetFormatAt"]
        [::std::mem::offset_of!(AMFIOCapsVtbl, GetFormatAt) - 56usize];
    ["Offset of field: AMFIOCapsVtbl::GetNumOfMemoryTypes"]
        [::std::mem::offset_of!(AMFIOCapsVtbl, GetNumOfMemoryTypes) - 64usize];
    ["Offset of field: AMFIOCapsVtbl::GetMemoryTypeAt"]
        [::std::mem::offset_of!(AMFIOCapsVtbl, GetMemoryTypeAt) - 72usize];
    ["Offset of field: AMFIOCapsVtbl::IsInterlacedSupported"]
        [::std::mem::offset_of!(AMFIOCapsVtbl, IsInterlacedSupported) - 80usize];
};
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct AMFIOCaps {
    pub pVtbl: *const AMFIOCapsVtbl,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFIOCaps"][::std::mem::size_of::<AMFIOCaps>() - 8usize];
    ["Alignment of AMFIOCaps"][::std::mem::align_of::<AMFIOCaps>() - 8usize];
    ["Offset of field: AMFIOCaps::pVtbl"][::std::mem::offset_of!(AMFIOCaps, pVtbl) - 0usize];
};
impl Default for AMFIOCaps {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFCapsVtbl {
    pub Acquire: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFCaps) -> amf_long>,
    pub Release: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFCaps) -> amf_long>,
    pub QueryInterface: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFCaps,
            interfaceID: *const AMFGuid,
            ppInterface: *mut *mut ::std::os::raw::c_void,
        ) -> AMF_RESULT,
    >,
    pub SetProperty: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFCaps,
            name: *const wchar_t,
            value: AMFVariantStruct,
        ) -> AMF_RESULT,
    >,
    pub GetProperty: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFCaps,
            name: *const wchar_t,
            pValue: *mut AMFVariantStruct,
        ) -> AMF_RESULT,
    >,
    pub HasProperty: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFCaps, name: *const wchar_t) -> amf_bool,
    >,
    pub GetPropertyCount:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFCaps) -> amf_size>,
    pub GetPropertyAt: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFCaps,
            index: amf_size,
            name: *mut wchar_t,
            nameSize: amf_size,
            pValue: *mut AMFVariantStruct,
        ) -> AMF_RESULT,
    >,
    pub Clear: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFCaps) -> AMF_RESULT>,
    pub AddTo: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFCaps,
            pDest: *mut AMFPropertyStorage,
            overwrite: amf_bool,
            deep: amf_bool,
        ) -> AMF_RESULT,
    >,
    pub CopyTo: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFCaps,
            pDest: *mut AMFPropertyStorage,
            deep: amf_bool,
        ) -> AMF_RESULT,
    >,
    pub AddObserver: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFCaps, pObserver: *mut AMFPropertyStorageObserver),
    >,
    pub RemoveObserver: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFCaps, pObserver: *mut AMFPropertyStorageObserver),
    >,
    pub GetAccelerationType:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFCaps) -> AMF_ACCELERATION_TYPE>,
    pub GetInputCaps: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFCaps, input: *mut *mut AMFIOCaps) -> AMF_RESULT,
    >,
    pub GetOutputCaps: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFCaps, output: *mut *mut AMFIOCaps) -> AMF_RESULT,
    >,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFCapsVtbl"][::std::mem::size_of::<AMFCapsVtbl>() - 128usize];
    ["Alignment of AMFCapsVtbl"][::std::mem::align_of::<AMFCapsVtbl>() - 8usize];
    ["Offset of field: AMFCapsVtbl::Acquire"]
        [::std::mem::offset_of!(AMFCapsVtbl, Acquire) - 0usize];
    ["Offset of field: AMFCapsVtbl::Release"]
        [::std::mem::offset_of!(AMFCapsVtbl, Release) - 8usize];
    ["Offset of field: AMFCapsVtbl::QueryInterface"]
        [::std::mem::offset_of!(AMFCapsVtbl, QueryInterface) - 16usize];
    ["Offset of field: AMFCapsVtbl::SetProperty"]
        [::std::mem::offset_of!(AMFCapsVtbl, SetProperty) - 24usize];
    ["Offset of field: AMFCapsVtbl::GetProperty"]
        [::std::mem::offset_of!(AMFCapsVtbl, GetProperty) - 32usize];
    ["Offset of field: AMFCapsVtbl::HasProperty"]
        [::std::mem::offset_of!(AMFCapsVtbl, HasProperty) - 40usize];
    ["Offset of field: AMFCapsVtbl::GetPropertyCount"]
        [::std::mem::offset_of!(AMFCapsVtbl, GetPropertyCount) - 48usize];
    ["Offset of field: AMFCapsVtbl::GetPropertyAt"]
        [::std::mem::offset_of!(AMFCapsVtbl, GetPropertyAt) - 56usize];
    ["Offset of field: AMFCapsVtbl::Clear"][::std::mem::offset_of!(AMFCapsVtbl, Clear) - 64usize];
    ["Offset of field: AMFCapsVtbl::AddTo"][::std::mem::offset_of!(AMFCapsVtbl, AddTo) - 72usize];
    ["Offset of field: AMFCapsVtbl::CopyTo"][::std::mem::offset_of!(AMFCapsVtbl, CopyTo) - 80usize];
    ["Offset of field: AMFCapsVtbl::AddObserver"]
        [::std::mem::offset_of!(AMFCapsVtbl, AddObserver) - 88usize];
    ["Offset of field: AMFCapsVtbl::RemoveObserver"]
        [::std::mem::offset_of!(AMFCapsVtbl, RemoveObserver) - 96usize];
    ["Offset of field: AMFCapsVtbl::GetAccelerationType"]
        [::std::mem::offset_of!(AMFCapsVtbl, GetAccelerationType) - 104usize];
    ["Offset of field: AMFCapsVtbl::GetInputCaps"]
        [::std::mem::offset_of!(AMFCapsVtbl, GetInputCaps) - 112usize];
    ["Offset of field: AMFCapsVtbl::GetOutputCaps"]
        [::std::mem::offset_of!(AMFCapsVtbl, GetOutputCaps) - 120usize];
};
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct AMFCaps {
    pub pVtbl: *const AMFCapsVtbl,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFCaps"][::std::mem::size_of::<AMFCaps>() - 8usize];
    ["Alignment of AMFCaps"][::std::mem::align_of::<AMFCaps>() - 8usize];
    ["Offset of field: AMFCaps::pVtbl"][::std::mem::offset_of!(AMFCaps, pVtbl) - 0usize];
};
impl Default for AMFCaps {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFDataAllocatorCBVtbl {
    pub Acquire:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFDataAllocatorCB) -> amf_long>,
    pub Release:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFDataAllocatorCB) -> amf_long>,
    pub QueryInterface: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFDataAllocatorCB,
            interfaceID: *const AMFGuid,
            ppInterface: *mut *mut ::std::os::raw::c_void,
        ) -> AMF_RESULT,
    >,
    pub AllocBuffer: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFDataAllocatorCB,
            type_: AMF_MEMORY_TYPE,
            size: amf_size,
            ppBuffer: *mut *mut AMFBuffer,
        ) -> AMF_RESULT,
    >,
    pub AllocSurface: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFDataAllocatorCB,
            type_: AMF_MEMORY_TYPE,
            format: AMF_SURFACE_FORMAT,
            width: amf_int32,
            height: amf_int32,
            hPitch: amf_int32,
            vPitch: amf_int32,
            ppSurface: *mut *mut AMFSurface,
        ) -> AMF_RESULT,
    >,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFDataAllocatorCBVtbl"][::std::mem::size_of::<AMFDataAllocatorCBVtbl>() - 40usize];
    ["Alignment of AMFDataAllocatorCBVtbl"]
        [::std::mem::align_of::<AMFDataAllocatorCBVtbl>() - 8usize];
    ["Offset of field: AMFDataAllocatorCBVtbl::Acquire"]
        [::std::mem::offset_of!(AMFDataAllocatorCBVtbl, Acquire) - 0usize];
    ["Offset of field: AMFDataAllocatorCBVtbl::Release"]
        [::std::mem::offset_of!(AMFDataAllocatorCBVtbl, Release) - 8usize];
    ["Offset of field: AMFDataAllocatorCBVtbl::QueryInterface"]
        [::std::mem::offset_of!(AMFDataAllocatorCBVtbl, QueryInterface) - 16usize];
    ["Offset of field: AMFDataAllocatorCBVtbl::AllocBuffer"]
        [::std::mem::offset_of!(AMFDataAllocatorCBVtbl, AllocBuffer) - 24usize];
    ["Offset of field: AMFDataAllocatorCBVtbl::AllocSurface"]
        [::std::mem::offset_of!(AMFDataAllocatorCBVtbl, AllocSurface) - 32usize];
};
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct AMFDataAllocatorCB {
    pub pVtbl: *const AMFDataAllocatorCBVtbl,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFDataAllocatorCB"][::std::mem::size_of::<AMFDataAllocatorCB>() - 8usize];
    ["Alignment of AMFDataAllocatorCB"][::std::mem::align_of::<AMFDataAllocatorCB>() - 8usize];
    ["Offset of field: AMFDataAllocatorCB::pVtbl"]
        [::std::mem::offset_of!(AMFDataAllocatorCB, pVtbl) - 0usize];
};
impl Default for AMFDataAllocatorCB {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFComponentOptimizationCallbackVtbl {
    pub OnComponentOptimizationProgress: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComponentOptimizationCallback,
            percent: amf_uint,
        ) -> AMF_RESULT,
    >,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFComponentOptimizationCallbackVtbl"]
        [::std::mem::size_of::<AMFComponentOptimizationCallbackVtbl>() - 8usize];
    ["Alignment of AMFComponentOptimizationCallbackVtbl"]
        [::std::mem::align_of::<AMFComponentOptimizationCallbackVtbl>() - 8usize];
    ["Offset of field: AMFComponentOptimizationCallbackVtbl::OnComponentOptimizationProgress"][::std::mem::offset_of!(
        AMFComponentOptimizationCallbackVtbl,
        OnComponentOptimizationProgress
    )
        - 0usize];
};
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct AMFComponentOptimizationCallback {
    pub pVtbl: *const AMFComponentOptimizationCallbackVtbl,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFComponentOptimizationCallback"]
        [::std::mem::size_of::<AMFComponentOptimizationCallback>() - 8usize];
    ["Alignment of AMFComponentOptimizationCallback"]
        [::std::mem::align_of::<AMFComponentOptimizationCallback>() - 8usize];
    ["Offset of field: AMFComponentOptimizationCallback::pVtbl"]
        [::std::mem::offset_of!(AMFComponentOptimizationCallback, pVtbl) - 0usize];
};
impl Default for AMFComponentOptimizationCallback {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFComponentVtbl {
    pub Acquire: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFComponent) -> amf_long>,
    pub Release: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFComponent) -> amf_long>,
    pub QueryInterface: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComponent,
            interfaceID: *const AMFGuid,
            ppInterface: *mut *mut ::std::os::raw::c_void,
        ) -> AMF_RESULT,
    >,
    pub SetProperty: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComponent,
            name: *const wchar_t,
            value: AMFVariantStruct,
        ) -> AMF_RESULT,
    >,
    pub GetProperty: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComponent,
            name: *const wchar_t,
            pValue: *mut AMFVariantStruct,
        ) -> AMF_RESULT,
    >,
    pub HasProperty: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFComponent, name: *const wchar_t) -> amf_bool,
    >,
    pub GetPropertyCount:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFComponent) -> amf_size>,
    pub GetPropertyAt: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComponent,
            index: amf_size,
            name: *mut wchar_t,
            nameSize: amf_size,
            pValue: *mut AMFVariantStruct,
        ) -> AMF_RESULT,
    >,
    pub Clear: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFComponent) -> AMF_RESULT>,
    pub AddTo: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComponent,
            pDest: *mut AMFPropertyStorage,
            overwrite: amf_bool,
            deep: amf_bool,
        ) -> AMF_RESULT,
    >,
    pub CopyTo: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComponent,
            pDest: *mut AMFPropertyStorage,
            deep: amf_bool,
        ) -> AMF_RESULT,
    >,
    pub AddObserver: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFComponent, pObserver: *mut AMFPropertyStorageObserver),
    >,
    pub RemoveObserver: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFComponent, pObserver: *mut AMFPropertyStorageObserver),
    >,
    pub GetPropertiesInfoCount:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFComponent) -> amf_size>,
    pub GetPropertyInfo: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComponent,
            name: *const wchar_t,
            ppInfo: *mut *const AMFPropertyInfo,
        ) -> AMF_RESULT,
    >,
    pub GetPropertyInfoAt: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComponent,
            index: amf_size,
            ppInfo: *mut *const AMFPropertyInfo,
        ) -> AMF_RESULT,
    >,
    pub ValidateProperty: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComponent,
            name: *const wchar_t,
            value: AMFVariantStruct,
            pOutValidated: *mut AMFVariantStruct,
        ) -> AMF_RESULT,
    >,
    pub Init: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComponent,
            format: AMF_SURFACE_FORMAT,
            width: amf_int32,
            height: amf_int32,
        ) -> AMF_RESULT,
    >,
    pub ReInit: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComponent,
            width: amf_int32,
            height: amf_int32,
        ) -> AMF_RESULT,
    >,
    pub Terminate:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFComponent) -> AMF_RESULT>,
    pub Drain: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFComponent) -> AMF_RESULT>,
    pub Flush: ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFComponent) -> AMF_RESULT>,
    pub SubmitInput: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFComponent, pData: *mut AMFData) -> AMF_RESULT,
    >,
    pub QueryOutput: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFComponent, ppData: *mut *mut AMFData) -> AMF_RESULT,
    >,
    pub GetContext:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFComponent) -> *mut AMFContext>,
    pub SetOutputDataAllocatorCB: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComponent,
            callback: *mut AMFDataAllocatorCB,
        ) -> AMF_RESULT,
    >,
    pub GetCaps: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFComponent, ppCaps: *mut *mut AMFCaps) -> AMF_RESULT,
    >,
    pub Optimize: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFComponent,
            pCallback: *mut AMFComponentOptimizationCallback,
        ) -> AMF_RESULT,
    >,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFComponentVtbl"][::std::mem::size_of::<AMFComponentVtbl>() - 224usize];
    ["Alignment of AMFComponentVtbl"][::std::mem::align_of::<AMFComponentVtbl>() - 8usize];
    ["Offset of field: AMFComponentVtbl::Acquire"]
        [::std::mem::offset_of!(AMFComponentVtbl, Acquire) - 0usize];
    ["Offset of field: AMFComponentVtbl::Release"]
        [::std::mem::offset_of!(AMFComponentVtbl, Release) - 8usize];
    ["Offset of field: AMFComponentVtbl::QueryInterface"]
        [::std::mem::offset_of!(AMFComponentVtbl, QueryInterface) - 16usize];
    ["Offset of field: AMFComponentVtbl::SetProperty"]
        [::std::mem::offset_of!(AMFComponentVtbl, SetProperty) - 24usize];
    ["Offset of field: AMFComponentVtbl::GetProperty"]
        [::std::mem::offset_of!(AMFComponentVtbl, GetProperty) - 32usize];
    ["Offset of field: AMFComponentVtbl::HasProperty"]
        [::std::mem::offset_of!(AMFComponentVtbl, HasProperty) - 40usize];
    ["Offset of field: AMFComponentVtbl::GetPropertyCount"]
        [::std::mem::offset_of!(AMFComponentVtbl, GetPropertyCount) - 48usize];
    ["Offset of field: AMFComponentVtbl::GetPropertyAt"]
        [::std::mem::offset_of!(AMFComponentVtbl, GetPropertyAt) - 56usize];
    ["Offset of field: AMFComponentVtbl::Clear"]
        [::std::mem::offset_of!(AMFComponentVtbl, Clear) - 64usize];
    ["Offset of field: AMFComponentVtbl::AddTo"]
        [::std::mem::offset_of!(AMFComponentVtbl, AddTo) - 72usize];
    ["Offset of field: AMFComponentVtbl::CopyTo"]
        [::std::mem::offset_of!(AMFComponentVtbl, CopyTo) - 80usize];
    ["Offset of field: AMFComponentVtbl::AddObserver"]
        [::std::mem::offset_of!(AMFComponentVtbl, AddObserver) - 88usize];
    ["Offset of field: AMFComponentVtbl::RemoveObserver"]
        [::std::mem::offset_of!(AMFComponentVtbl, RemoveObserver) - 96usize];
    ["Offset of field: AMFComponentVtbl::GetPropertiesInfoCount"]
        [::std::mem::offset_of!(AMFComponentVtbl, GetPropertiesInfoCount) - 104usize];
    ["Offset of field: AMFComponentVtbl::GetPropertyInfo"]
        [::std::mem::offset_of!(AMFComponentVtbl, GetPropertyInfo) - 112usize];
    ["Offset of field: AMFComponentVtbl::GetPropertyInfoAt"]
        [::std::mem::offset_of!(AMFComponentVtbl, GetPropertyInfoAt) - 120usize];
    ["Offset of field: AMFComponentVtbl::ValidateProperty"]
        [::std::mem::offset_of!(AMFComponentVtbl, ValidateProperty) - 128usize];
    ["Offset of field: AMFComponentVtbl::Init"]
        [::std::mem::offset_of!(AMFComponentVtbl, Init) - 136usize];
    ["Offset of field: AMFComponentVtbl::ReInit"]
        [::std::mem::offset_of!(AMFComponentVtbl, ReInit) - 144usize];
    ["Offset of field: AMFComponentVtbl::Terminate"]
        [::std::mem::offset_of!(AMFComponentVtbl, Terminate) - 152usize];
    ["Offset of field: AMFComponentVtbl::Drain"]
        [::std::mem::offset_of!(AMFComponentVtbl, Drain) - 160usize];
    ["Offset of field: AMFComponentVtbl::Flush"]
        [::std::mem::offset_of!(AMFComponentVtbl, Flush) - 168usize];
    ["Offset of field: AMFComponentVtbl::SubmitInput"]
        [::std::mem::offset_of!(AMFComponentVtbl, SubmitInput) - 176usize];
    ["Offset of field: AMFComponentVtbl::QueryOutput"]
        [::std::mem::offset_of!(AMFComponentVtbl, QueryOutput) - 184usize];
    ["Offset of field: AMFComponentVtbl::GetContext"]
        [::std::mem::offset_of!(AMFComponentVtbl, GetContext) - 192usize];
    ["Offset of field: AMFComponentVtbl::SetOutputDataAllocatorCB"]
        [::std::mem::offset_of!(AMFComponentVtbl, SetOutputDataAllocatorCB) - 200usize];
    ["Offset of field: AMFComponentVtbl::GetCaps"]
        [::std::mem::offset_of!(AMFComponentVtbl, GetCaps) - 208usize];
    ["Offset of field: AMFComponentVtbl::Optimize"]
        [::std::mem::offset_of!(AMFComponentVtbl, Optimize) - 216usize];
};
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct AMFComponent {
    pub pVtbl: *const AMFComponentVtbl,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFComponent"][::std::mem::size_of::<AMFComponent>() - 8usize];
    ["Alignment of AMFComponent"][::std::mem::align_of::<AMFComponent>() - 8usize];
    ["Offset of field: AMFComponent::pVtbl"][::std::mem::offset_of!(AMFComponent, pVtbl) - 0usize];
};
impl Default for AMFComponent {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct AMFFactoryVtbl {
    pub CreateContext: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFFactory, ppContext: *mut *mut AMFContext) -> AMF_RESULT,
    >,
    pub CreateComponent: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFFactory,
            pContext: *mut AMFContext,
            id: *const wchar_t,
            ppComponent: *mut *mut AMFComponent,
        ) -> AMF_RESULT,
    >,
    pub SetCacheFolder: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFFactory, path: *const wchar_t) -> AMF_RESULT,
    >,
    pub GetCacheFolder:
        ::std::option::Option<unsafe extern "C" fn(pThis: *mut AMFFactory) -> *const wchar_t>,
    pub GetDebug: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFFactory, ppDebug: *mut *mut AMFDebug) -> AMF_RESULT,
    >,
    pub GetTrace: ::std::option::Option<
        unsafe extern "C" fn(pThis: *mut AMFFactory, ppTrace: *mut *mut AMFTrace) -> AMF_RESULT,
    >,
    pub GetPrograms: ::std::option::Option<
        unsafe extern "C" fn(
            pThis: *mut AMFFactory,
            ppPrograms: *mut *mut AMFPrograms,
        ) -> AMF_RESULT,
    >,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFFactoryVtbl"][::std::mem::size_of::<AMFFactoryVtbl>() - 56usize];
    ["Alignment of AMFFactoryVtbl"][::std::mem::align_of::<AMFFactoryVtbl>() - 8usize];
    ["Offset of field: AMFFactoryVtbl::CreateContext"]
        [::std::mem::offset_of!(AMFFactoryVtbl, CreateContext) - 0usize];
    ["Offset of field: AMFFactoryVtbl::CreateComponent"]
        [::std::mem::offset_of!(AMFFactoryVtbl, CreateComponent) - 8usize];
    ["Offset of field: AMFFactoryVtbl::SetCacheFolder"]
        [::std::mem::offset_of!(AMFFactoryVtbl, SetCacheFolder) - 16usize];
    ["Offset of field: AMFFactoryVtbl::GetCacheFolder"]
        [::std::mem::offset_of!(AMFFactoryVtbl, GetCacheFolder) - 24usize];
    ["Offset of field: AMFFactoryVtbl::GetDebug"]
        [::std::mem::offset_of!(AMFFactoryVtbl, GetDebug) - 32usize];
    ["Offset of field: AMFFactoryVtbl::GetTrace"]
        [::std::mem::offset_of!(AMFFactoryVtbl, GetTrace) - 40usize];
    ["Offset of field: AMFFactoryVtbl::GetPrograms"]
        [::std::mem::offset_of!(AMFFactoryVtbl, GetPrograms) - 48usize];
};
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct AMFFactory {
    pub pVtbl: *const AMFFactoryVtbl,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of AMFFactory"][::std::mem::size_of::<AMFFactory>() - 8usize];
    ["Alignment of AMFFactory"][::std::mem::align_of::<AMFFactory>() - 8usize];
    ["Offset of field: AMFFactory::pVtbl"][::std::mem::offset_of!(AMFFactory, pVtbl) - 0usize];
};
impl Default for AMFFactory {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type __builtin_va_list = *mut ::std::os::raw::c_char;
