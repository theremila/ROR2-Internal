use std::ffi::{CStr, CString, c_char, c_void};

use hudhook::windows::Win32::Foundation::HMODULE;

use crate::memory;

pub type MonoDomain = c_void;
pub type MonoThread = c_void;
pub type MonoAssembly = c_void;
pub type MonoImage = c_void;
pub type MonoClass = c_void;
pub type MonoClassField = c_void;
pub type MonoMethod = c_void;
pub type MonoObject = c_void;
pub type MonoVTable = c_void;
pub type MonoType = c_void;

type MonoFunc = unsafe extern "C" fn(*mut c_void, *mut c_void);

type FnGetRootDomain = unsafe extern "C" fn() -> *mut MonoDomain;
type FnThreadAttach = unsafe extern "C" fn(*mut MonoDomain) -> *mut MonoThread;
type FnDomainAssemblyOpen =
    unsafe extern "C" fn(*mut MonoDomain, *const c_char) -> *mut MonoAssembly;
type FnAssemblyForeach = unsafe extern "C" fn(MonoFunc, *mut c_void);
type FnAssemblyGetImage = unsafe extern "C" fn(*mut MonoAssembly) -> *mut MonoImage;
type FnImageGetName = unsafe extern "C" fn(*mut MonoImage) -> *const c_char;
type FnClassFromName =
    unsafe extern "C" fn(*mut MonoImage, *const c_char, *const c_char) -> *mut MonoClass;
type FnClassGetFieldFromName =
    unsafe extern "C" fn(*mut MonoClass, *const c_char) -> *mut MonoClassField;
type FnFieldGetOffset = unsafe extern "C" fn(*mut MonoClassField) -> u32;
type FnClassVTable = unsafe extern "C" fn(*mut MonoDomain, *mut MonoClass) -> *mut MonoVTable;
type FnFieldStaticGetValue =
    unsafe extern "C" fn(*mut MonoVTable, *mut MonoClassField, *mut c_void);
type FnClassGetMethodFromName =
    unsafe extern "C" fn(*mut MonoClass, *const c_char, i32) -> *mut MonoMethod;
type FnCompileMethod = unsafe extern "C" fn(*mut MonoMethod) -> *mut c_void;
type FnRuntimeInvoke = unsafe extern "C" fn(
    *mut MonoMethod,
    *mut c_void,
    *mut *mut c_void,
    *mut *mut MonoObject,
) -> *mut MonoObject;
type FnObjectGetClass = unsafe extern "C" fn(*mut MonoObject) -> *mut MonoClass;
type FnClassGetType = unsafe extern "C" fn(*mut MonoClass) -> *mut MonoType;
type FnTypeGetObject = unsafe extern "C" fn(*mut MonoDomain, *mut MonoType) -> *mut MonoObject;
type FnObjectUnbox = unsafe extern "C" fn(*mut MonoObject) -> *mut c_void;

/// Dynamic bindings to Unity's `mono-2.0-bdwgc.dll`.
#[allow(dead_code)]
pub struct MonoApi {
    module: HMODULE,
    get_root_domain: FnGetRootDomain,
    thread_attach: FnThreadAttach,
    domain_assembly_open: FnDomainAssemblyOpen,
    assembly_foreach: FnAssemblyForeach,
    assembly_get_image: FnAssemblyGetImage,
    image_get_name: FnImageGetName,
    class_from_name: FnClassFromName,
    class_get_field_from_name: FnClassGetFieldFromName,
    field_get_offset: FnFieldGetOffset,
    class_vtable: FnClassVTable,
    field_static_get_value: FnFieldStaticGetValue,
    class_get_method_from_name: FnClassGetMethodFromName,
    compile_method: FnCompileMethod,
    runtime_invoke: FnRuntimeInvoke,
    object_get_class: FnObjectGetClass,
    class_get_type: FnClassGetType,
    type_get_object: FnTypeGetObject,
    object_unbox: FnObjectUnbox,
}

unsafe impl Send for MonoApi {}
unsafe impl Sync for MonoApi {}

struct FindImageCtx<'a> {
    api: &'a MonoApi,
    target: &'a str,
    found: *mut MonoImage,
}

unsafe extern "C" fn find_image_cb(assembly: *mut c_void, user_data: *mut c_void) {
    let ctx = unsafe { &mut *(user_data as *mut FindImageCtx<'_>) };
    if !ctx.found.is_null() || assembly.is_null() {
        return;
    }

    let image = unsafe { (ctx.api.assembly_get_image)(assembly) };
    if image.is_null() {
        return;
    }

    let name_ptr = unsafe { (ctx.api.image_get_name)(image) };
    if name_ptr.is_null() {
        return;
    }

    let name = unsafe { CStr::from_ptr(name_ptr) }.to_string_lossy();
    let stripped = name.strip_suffix(".dll").unwrap_or(&name);
    if stripped.eq_ignore_ascii_case(ctx.target) || name.eq_ignore_ascii_case(ctx.target) {
        ctx.found = image;
    }
}

impl MonoApi {
    pub fn load() -> Option<Self> {
        let module = memory::get_module_handle("mono-2.0-bdwgc.dll")?;

        unsafe {
            Some(Self {
                module,
                get_root_domain: resolve(module, "mono_get_root_domain")?,
                thread_attach: resolve(module, "mono_thread_attach")?,
                domain_assembly_open: resolve(module, "mono_domain_assembly_open")?,
                assembly_foreach: resolve(module, "mono_assembly_foreach")?,
                assembly_get_image: resolve(module, "mono_assembly_get_image")?,
                image_get_name: resolve(module, "mono_image_get_name")?,
                class_from_name: resolve(module, "mono_class_from_name")?,
                class_get_field_from_name: resolve(module, "mono_class_get_field_from_name")?,
                field_get_offset: resolve(module, "mono_field_get_offset")?,
                class_vtable: resolve(module, "mono_class_vtable")?,
                field_static_get_value: resolve(module, "mono_field_static_get_value")?,
                class_get_method_from_name: resolve(module, "mono_class_get_method_from_name")?,
                compile_method: resolve(module, "mono_compile_method")?,
                runtime_invoke: resolve(module, "mono_runtime_invoke")?,
                object_get_class: resolve(module, "mono_object_get_class")?,
                class_get_type: resolve(module, "mono_class_get_type")?,
                type_get_object: resolve(module, "mono_type_get_object")?,
                object_unbox: resolve(module, "mono_object_unbox")?,
            })
        }
    }

    pub fn root_domain(&self) -> *mut MonoDomain {
        unsafe { (self.get_root_domain)() }
    }

    pub fn attach_current_thread(&self) -> *mut MonoThread {
        let domain = self.root_domain();
        if domain.is_null() {
            return std::ptr::null_mut();
        }
        unsafe { (self.thread_attach)(domain) }
    }

    pub fn find_image(&self, assembly_name: &str) -> Option<*mut MonoImage> {
        let mut ctx = FindImageCtx {
            api: self,
            target: assembly_name,
            found: std::ptr::null_mut(),
        };
        unsafe {
            (self.assembly_foreach)(find_image_cb, (&mut ctx as *mut FindImageCtx<'_>).cast());
        }
        if !ctx.found.is_null() {
            return Some(ctx.found);
        }

        let domain = self.root_domain();
        if domain.is_null() {
            return None;
        }
        let c_name = CString::new(assembly_name).ok()?;
        let assembly = unsafe { (self.domain_assembly_open)(domain, c_name.as_ptr()) };
        if assembly.is_null() {
            return None;
        }
        let image = unsafe { (self.assembly_get_image)(assembly) };
        (!image.is_null()).then_some(image)
    }

    pub fn find_class(
        &self,
        image: *mut MonoImage,
        namespace: &str,
        name: &str,
    ) -> Option<*mut MonoClass> {
        let c_ns = CString::new(namespace).ok()?;
        let c_name = CString::new(name).ok()?;
        let class = unsafe { (self.class_from_name)(image, c_ns.as_ptr(), c_name.as_ptr()) };
        (!class.is_null()).then_some(class)
    }

    pub fn find_field(&self, class: *mut MonoClass, field_name: &str) -> Option<*mut MonoClassField> {
        let c_field = CString::new(field_name).ok()?;
        let field = unsafe { (self.class_get_field_from_name)(class, c_field.as_ptr()) };
        (!field.is_null()).then_some(field)
    }

    pub fn field_offset(&self, class: *mut MonoClass, field_name: &str) -> Option<u32> {
        let field = self.find_field(class, field_name)?;
        Some(unsafe { (self.field_get_offset)(field) })
    }

    pub fn static_field_ptr(&self, class: *mut MonoClass, field: *mut MonoClassField) -> Option<usize> {
        let domain = self.root_domain();
        if domain.is_null() {
            return None;
        }
        let vtable = unsafe { (self.class_vtable)(domain, class) };
        if vtable.is_null() {
            return None;
        }
        let mut value: usize = 0;
        unsafe {
            (self.field_static_get_value)(vtable, field, (&mut value as *mut usize).cast());
        }
        (value != 0).then_some(value)
    }

    pub fn find_method(
        &self,
        class: *mut MonoClass,
        method_name: &str,
        param_count: i32,
    ) -> Option<*mut MonoMethod> {
        let c_method = CString::new(method_name).ok()?;
        let method =
            unsafe { (self.class_get_method_from_name)(class, c_method.as_ptr(), param_count) };
        (!method.is_null()).then_some(method)
    }

    pub fn compile_method(&self, method: *mut MonoMethod) -> Option<*mut c_void> {
        let addr = unsafe { (self.compile_method)(method) };
        (!addr.is_null()).then_some(addr)
    }

    pub fn object_class(&self, obj: *mut MonoObject) -> Option<*mut MonoClass> {
        if obj.is_null() {
            return None;
        }
        let cls = unsafe { (self.object_get_class)(obj) };
        (!cls.is_null()).then_some(cls)
    }

    pub fn type_object(&self, class: *mut MonoClass) -> Option<*mut MonoObject> {
        let domain = self.root_domain();
        if domain.is_null() {
            return None;
        }
        let ty = unsafe { (self.class_get_type)(class) };
        if ty.is_null() {
            return None;
        }
        let obj = unsafe { (self.type_get_object)(domain, ty) };
        (!obj.is_null()).then_some(obj)
    }

    /// Invokes a Mono method and returns the result object if no exception occurred.
    ///
    /// # Safety
    /// Caller must ensure `method`, `instance`, and `params` match the managed signature.
    pub unsafe fn invoke(
        &self,
        method: *mut MonoMethod,
        instance: *mut c_void,
        params: *mut *mut c_void,
    ) -> Option<*mut MonoObject> {
        let mut exc: *mut MonoObject = std::ptr::null_mut();
        let res = unsafe { (self.runtime_invoke)(method, instance, params, &mut exc) };
        if !exc.is_null() {
            return None;
        }
        (!res.is_null()).then_some(res)
    }

    /// Invokes a void Mono method and returns `true` if no exception occurred.
    ///
    /// # Safety
    /// Caller must ensure `method`, `instance`, and `params` match the managed signature.
    pub unsafe fn invoke_void(
        &self,
        method: *mut MonoMethod,
        instance: *mut c_void,
        params: *mut *mut c_void,
    ) -> bool {
        let mut exc: *mut MonoObject = std::ptr::null_mut();
        unsafe {
            (self.runtime_invoke)(method, instance, params, &mut exc);
        }
        exc.is_null()
    }

    /// Unboxes a primitive value `T` from a boxed `MonoObject`.
    ///
    /// # Safety
    /// `obj` must be a non-null boxed `T`.
    pub unsafe fn unbox<T: Copy>(&self, obj: *mut MonoObject) -> Option<T> {
        if obj.is_null() {
            return None;
        }
        let ptr = unsafe { (self.object_unbox)(obj) };
        if ptr.is_null() {
            return None;
        }
        Some(unsafe { memory::read::<T>(ptr as usize) })
    }

    /// Reads elements from a managed `System.Collections.Generic.List<T>` of reference types.
    ///
    /// # Safety
    /// `list_ptr` must be a valid managed `List<T>` pointer.
    pub unsafe fn read_ref_list(&self, list_ptr: usize, out: &mut Vec<usize>) {
        out.clear();
        if list_ptr == 0 {
            return;
        }
        let Some(cls) = self.object_class(list_ptr as *mut MonoObject) else {
            return;
        };
        let (Some(items_off), Some(size_off)) = (
            self.field_offset(cls, "_items"),
            self.field_offset(cls, "_size"),
        ) else {
            return;
        };

        let size = unsafe { memory::read::<i32>(list_ptr + size_off as usize) };
        if size <= 0 || size > 4096 {
            return;
        }
        let items_arr = unsafe { memory::read::<usize>(list_ptr + items_off as usize) };
        if items_arr == 0 {
            return;
        }

        // Mono 64-bit array layout: MonoObject (0x10) + bounds (0x08) + max_length (0x08) = 0x20.
        const ARRAY_DATA_OFFSET: usize = 0x20;
        let count = size as usize;
        out.reserve(count);
        for i in 0..count {
            let elem = unsafe { memory::read::<usize>(items_arr + ARRAY_DATA_OFFSET + i * 8) };
            if elem != 0 {
                out.push(elem);
            }
        }
    }
}

unsafe fn resolve<T: Copy>(module: HMODULE, symbol: &str) -> Option<T> {
    let ptr = memory::get_proc_address(module, symbol)?;
    Some(unsafe { std::mem::transmute_copy(&ptr) })
}
