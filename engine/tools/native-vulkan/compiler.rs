// SPDX-License-Identifier: GPL-3.0-or-later
//! Compile-only layout for PengVIn's indexed ABI. No descriptors are populated
//! and no command buffers are submitted with these pipelines.
use ash::{Entry, vk};
use std::ffi::CStr;

pub struct Compiler {
    _entry: Entry,
    instance: ash::Instance,
    device: ash::Device,
    set: vk::DescriptorSetLayout,
    layout: vk::PipelineLayout,
    cache: vk::PipelineCache,
}

impl Compiler {
    pub fn open(selector: &str) -> Result<Self, Box<dyn std::error::Error>> {
        // SAFETY: all Vulkan structures and backing slices live through each
        // call. This short-lived validation process exits on setup failure.
        unsafe {
            let entry = Entry::load()?;
            let app = vk::ApplicationInfo::default()
                .api_version(vk::API_VERSION_1_3)
                .application_name(c"OceanBay shader check");
            let instance = entry.create_instance(
                &vk::InstanceCreateInfo::default().application_info(&app),
                None,
            )?;
            let gpu = instance
                .enumerate_physical_devices()?
                .into_iter()
                .find(|&gpu| {
                    let p = instance.get_physical_device_properties(gpu);
                    p.vendor_id == 0x10de
                        && p.api_version >= vk::API_VERSION_1_3
                        && p.limits.max_push_constants_size >= 256
                        && CStr::from_ptr(p.device_name.as_ptr())
                            .to_string_lossy()
                            .to_lowercase()
                            .contains(&selector.to_lowercase())
                })
                .ok_or("No matching NVIDIA Vulkan 1.3 device with 256-byte push constants")?;
            let properties = instance.get_physical_device_properties(gpu);
            println!(
                "Compiling on {}",
                CStr::from_ptr(properties.device_name.as_ptr()).to_string_lossy()
            );
            let family = instance
                .get_physical_device_queue_family_properties(gpu)
                .iter()
                .position(|q| q.queue_flags.contains(vk::QueueFlags::COMPUTE))
                .ok_or("No compute queue")?;
            let queues = [vk::DeviceQueueCreateInfo::default()
                .queue_family_index(family as u32)
                .queue_priorities(&[1.0])];
            let mut f12 = vk::PhysicalDeviceVulkan12Features::default()
                .shader_float16(true)
                .runtime_descriptor_array(true)
                .buffer_device_address(true)
                .vulkan_memory_model(true)
                .vulkan_memory_model_device_scope(true)
                .descriptor_indexing(true)
                .shader_sampled_image_array_non_uniform_indexing(true)
                .shader_storage_image_array_non_uniform_indexing(true);
            let features = vk::PhysicalDeviceFeatures::default()
                .shader_int16(true)
                .shader_int64(true)
                .shader_float64(true)
                .shader_storage_image_read_without_format(true)
                .shader_storage_image_write_without_format(true)
                .shader_storage_image_array_dynamic_indexing(true)
                .shader_sampled_image_array_dynamic_indexing(true)
                .shader_storage_image_extended_formats(true)
                .image_cube_array(true);
            let device = instance.create_device(
                gpu,
                &vk::DeviceCreateInfo::default()
                    .enabled_features(&features)
                    .queue_create_infos(&queues)
                    .push_next(&mut f12),
                None,
            )?;
            let bindings: Vec<_> = (0..64)
                .map(|i| {
                    let ty = match i {
                        0 => vk::DescriptorType::UNIFORM_BUFFER,
                        1 => vk::DescriptorType::SAMPLER,
                        2..=28 => vk::DescriptorType::SAMPLED_IMAGE,
                        _ => vk::DescriptorType::STORAGE_IMAGE,
                    };
                    vk::DescriptorSetLayoutBinding::default()
                        .binding(i)
                        .descriptor_type(ty)
                        .descriptor_count(1)
                        .stage_flags(vk::ShaderStageFlags::COMPUTE)
                })
                .collect();
            let set = device.create_descriptor_set_layout(
                &vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings),
                None,
            )?;
            let ranges = [vk::PushConstantRange::default()
                .stage_flags(vk::ShaderStageFlags::COMPUTE)
                .size(256)];
            let layout = device.create_pipeline_layout(
                &vk::PipelineLayoutCreateInfo::default()
                    .set_layouts(&[set])
                    .push_constant_ranges(&ranges),
                None,
            )?;
            let cache =
                device.create_pipeline_cache(&vk::PipelineCacheCreateInfo::default(), None)?;
            Ok(Self {
                _entry: entry,
                instance,
                device,
                set,
                layout,
                cache,
            })
        }
    }
    pub fn compile(&self, words: &[u32]) -> Result<(), vk::Result> {
        // SAFETY: caller supplies a spirv-val checked module from the translator.
        // No work references the pipeline after creation.
        unsafe {
            let module = self
                .device
                .create_shader_module(&vk::ShaderModuleCreateInfo::default().code(words), None)?;
            let stage = vk::PipelineShaderStageCreateInfo::default()
                .stage(vk::ShaderStageFlags::COMPUTE)
                .name(c"main")
                .module(module);
            let result = self.device.create_compute_pipelines(
                self.cache,
                &[vk::ComputePipelineCreateInfo::default()
                    .stage(stage)
                    .layout(self.layout)],
                None,
            );
            self.device.destroy_shader_module(module, None);
            let (handles, status) = match result {
                Ok(p) => (p, Ok(())),
                Err((p, e)) => (p, Err(e)),
            };
            for p in handles {
                self.device.destroy_pipeline(p, None);
            }
            status
        }
    }
}

impl Drop for Compiler {
    fn drop(&mut self) {
        // SAFETY: no queues were submitted and all pipelines have been destroyed.
        unsafe {
            self.device.destroy_pipeline_cache(self.cache, None);
            self.device.destroy_pipeline_layout(self.layout, None);
            self.device.destroy_descriptor_set_layout(self.set, None);
            self.device.destroy_device(None);
            self.instance.destroy_instance(None);
        }
    }
}
