use super::{Guid, Handle, Hresult, descriptors, pipeline};
use std::ffi::c_void;

type Slot = *const c_void;

#[repr(C)]
pub struct Interface {
    pub query: unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> Hresult,
    pub add: unsafe extern "system" fn(*mut c_void) -> u32,
    pub release: unsafe extern "system" fn(*mut c_void) -> u32,
}

#[repr(C)]
pub struct Blob {
    pub base: Interface,
    pub pointer: unsafe extern "system" fn(*mut c_void) -> *const c_void,
    pub size: unsafe extern "system" fn(*mut c_void) -> usize,
}

#[repr(C)]
pub struct Adapter {
    pub base: Interface,
    pub pad: [Slot; 7],
    pub desc: unsafe extern "system" fn(*mut c_void, *mut descriptors::Adapter) -> Hresult,
}

#[repr(C)]
pub struct Factory4 {
    pub base: Interface,
    pub pad0: [Slot; 5],
    pub associate: unsafe extern "system" fn(*mut c_void, Handle, u32) -> Hresult,
    pub pad1: [Slot; 3],
    pub adapters: unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> Hresult,
    pub pad2: [Slot; 2],
    pub swapchain: unsafe extern "system" fn(
        *mut c_void,
        *mut c_void,
        Handle,
        *const descriptors::Chain,
        *const c_void,
        *mut c_void,
        *mut *mut c_void,
    ) -> Hresult,
    pub pad3: [Slot; 11],
    pub warp: unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> Hresult,
}

#[repr(C)]
pub struct Chain {
    pub base: Interface,
    pub pad0: [Slot; 5],
    pub present: unsafe extern "system" fn(*mut c_void, u32, u32) -> Hresult,
    pub buffer:
        unsafe extern "system" fn(*mut c_void, u32, *const Guid, *mut *mut c_void) -> Hresult,
    pub pad1: [Slot; 3],
    pub resize: unsafe extern "system" fn(*mut c_void, u32, u32, u32, u32, u32) -> Hresult,
    pub pad2: [Slot; 2],
    pub stats: unsafe extern "system" fn(*mut c_void, *mut descriptors::Stats) -> Hresult,
    pub count: unsafe extern "system" fn(*mut c_void, *mut u32) -> Hresult,
    pub pad3: [Slot; 18],
    pub index: unsafe extern "system" fn(*mut c_void) -> u32,
}

#[repr(C)]
pub struct Factory6 {
    pub base: Factory4,
    pub check: Slot,
    pub prefer:
        unsafe extern "system" fn(*mut c_void, u32, u32, *const Guid, *mut *mut c_void) -> Hresult,
}

#[repr(C)]
pub struct Device {
    pub base: Interface,
    pub pad0: [Slot; 5],
    pub queue: unsafe extern "system" fn(
        *mut c_void,
        *const descriptors::Queue,
        *const Guid,
        *mut *mut c_void,
    ) -> Hresult,
    pub allocator:
        unsafe extern "system" fn(*mut c_void, u32, *const Guid, *mut *mut c_void) -> Hresult,
    pub pipeline: unsafe extern "system" fn(
        *mut c_void,
        *const pipeline::Pipeline,
        *const Guid,
        *mut *mut c_void,
    ) -> Hresult,
    pub compute: Slot,
    pub list: unsafe extern "system" fn(
        *mut c_void,
        u32,
        u32,
        *mut c_void,
        *mut c_void,
        *const Guid,
        *mut *mut c_void,
    ) -> Hresult,
    pub feature: Slot,
    pub heap: unsafe extern "system" fn(
        *mut c_void,
        *const descriptors::Heap,
        *const Guid,
        *mut *mut c_void,
    ) -> Hresult,
    pub increment: unsafe extern "system" fn(*mut c_void, u32) -> u32,
    pub root: unsafe extern "system" fn(
        *mut c_void,
        u32,
        *const c_void,
        usize,
        *const Guid,
        *mut *mut c_void,
    ) -> Hresult,
    pub cbv: Slot,
    pub srv: unsafe extern "system" fn(
        *mut c_void,
        *mut c_void,
        *const descriptors::Shader,
        descriptors::Cpu,
    ),
    pub uav: Slot,
    pub rtv: unsafe extern "system" fn(
        *mut c_void,
        *mut c_void,
        *const descriptors::Target,
        descriptors::Cpu,
    ),
    pub pad1: [Slot; 4],
    pub allocation: unsafe extern "system" fn(
        *mut c_void,
        *mut descriptors::Allocation,
        u32,
        u32,
        *const descriptors::Resource,
    ) -> *mut descriptors::Allocation,
    pub custom: Slot,
    pub resource: unsafe extern "system" fn(
        *mut c_void,
        *const descriptors::Props,
        u32,
        *const descriptors::Resource,
        u32,
        *const descriptors::Clear,
        *const Guid,
        *mut *mut c_void,
    ) -> Hresult,
    pub pad2: [Slot; 8],
    pub fence:
        unsafe extern "system" fn(*mut c_void, u64, u32, *const Guid, *mut *mut c_void) -> Hresult,
    pub removed: unsafe extern "system" fn(*mut c_void) -> Hresult,
    pub footprints: Slot,
    pub query: unsafe extern "system" fn(
        *mut c_void,
        *const descriptors::Query,
        *const Guid,
        *mut *mut c_void,
    ) -> Hresult,
}

#[repr(C)]
pub struct Queue {
    pub base: Interface,
    pub pad0: [Slot; 7],
    pub execute: unsafe extern "system" fn(*mut c_void, u32, *const *mut c_void),
    pub pad1: [Slot; 3],
    pub signal: unsafe extern "system" fn(*mut c_void, *mut c_void, u64) -> Hresult,
    pub wait: Slot,
    pub frequency: unsafe extern "system" fn(*mut c_void, *mut u64) -> Hresult,
}

#[repr(C)]
pub struct List {
    pub base: Interface,
    pub pad0: [Slot; 6],
    pub close: unsafe extern "system" fn(*mut c_void) -> Hresult,
    pub reset: unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void) -> Hresult,
    pub clear: Slot,
    pub draw: unsafe extern "system" fn(*mut c_void, u32, u32, u32, u32),
    pub pad1: [Slot; 2],
    pub transfer: unsafe extern "system" fn(*mut c_void, *mut c_void, u64, *mut c_void, u64, u64),
    pub blit: unsafe extern "system" fn(
        *mut c_void,
        *const descriptors::Location,
        u32,
        u32,
        u32,
        *const descriptors::Location,
        *const c_void,
    ),
    pub copy: unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void),
    pub pad2: [Slot; 2],
    pub topology: unsafe extern "system" fn(*mut c_void, u32),
    pub viewports: unsafe extern "system" fn(*mut c_void, u32, *const descriptors::Viewport),
    pub scissors: unsafe extern "system" fn(*mut c_void, u32, *const descriptors::Scissor),
    pub pad3: [Slot; 2],
    pub pipeline: unsafe extern "system" fn(*mut c_void, *mut c_void),
    pub barrier: unsafe extern "system" fn(*mut c_void, u32, *const descriptors::Barrier),
    pub bundle: Slot,
    pub heaps: unsafe extern "system" fn(*mut c_void, u32, *const *mut c_void),
    pub compute: Slot,
    pub root: unsafe extern "system" fn(*mut c_void, *mut c_void),
    pub bindings: Slot,
    pub table: unsafe extern "system" fn(*mut c_void, u32, descriptors::Gpu),
    pub pad4: [Slot; 3],
    pub constants: unsafe extern "system" fn(*mut c_void, u32, u32, *const c_void, u32),
    pub pad5: [Slot; 3],
    pub srv: unsafe extern "system" fn(*mut c_void, u32, u64),
    pub pad6: [Slot; 5],
    pub targets: unsafe extern "system" fn(
        *mut c_void,
        u32,
        *const descriptors::Cpu,
        i32,
        *const descriptors::Cpu,
    ),
    pub depth: Slot,
    pub clearrtv:
        unsafe extern "system" fn(*mut c_void, descriptors::Cpu, *const f32, u32, *const c_void),
    pub pad7: [Slot; 4],
    pub stamp: unsafe extern "system" fn(*mut c_void, *mut c_void, u32, u32),
    pub resolve:
        unsafe extern "system" fn(*mut c_void, *mut c_void, u32, u32, u32, *mut c_void, u64),
}

#[repr(C)]
pub struct Fence {
    pub base: Interface,
    pub pad0: [Slot; 5],
    pub completed: unsafe extern "system" fn(*mut c_void) -> u64,
    pub event: unsafe extern "system" fn(*mut c_void, u64, Handle) -> Hresult,
}

#[repr(C)]
pub struct Heap {
    pub base: Interface,
    pub pad0: [Slot; 6],
    pub cpustart:
        unsafe extern "system" fn(*mut c_void, *mut descriptors::Cpu) -> *mut descriptors::Cpu,
    pub gpustart:
        unsafe extern "system" fn(*mut c_void, *mut descriptors::Gpu) -> *mut descriptors::Gpu,
}

#[repr(C)]
pub struct Resource {
    pub base: Interface,
    pub pad0: [Slot; 5],
    pub map: unsafe extern "system" fn(
        *mut c_void,
        u32,
        *const descriptors::Range,
        *mut *mut c_void,
    ) -> Hresult,
    pub unmap: unsafe extern "system" fn(*mut c_void, u32, *const descriptors::Range),
    pub desc: unsafe extern "system" fn(
        *mut c_void,
        *mut descriptors::Resource,
    ) -> *mut descriptors::Resource,
    pub address: unsafe extern "system" fn(*mut c_void) -> u64,
}
