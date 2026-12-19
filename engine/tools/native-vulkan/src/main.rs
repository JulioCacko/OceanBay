// SPDX-License-Identifier: GPL-3.0-or-later
//! Standalone Vulkan backend bring-up. No DXGI, D3D12 or translation DLLs.
mod graphics;
use ash::{Entry, vk};
use std::{error::Error, ffi::CStr, io::Cursor};

const WORDS: u32 = 4096;
const SIZE: u64 = WORDS as u64 * 4;

fn main() -> Result<(), Box<dyn Error>> {
    let selector = std::env::args().nth(1).unwrap_or_default().to_lowercase();
    // SAFETY: The loader outlives the instance and device. All queue work is
    // fenced before host access or destruction. A failed probe exits this process.
    unsafe {
        let entry = Entry::load()?;
        let app = vk::ApplicationInfo::default()
            .application_name(c"OceanBay")
            .api_version(vk::API_VERSION_1_3);
        let instance = entry.create_instance(
            &vk::InstanceCreateInfo::default().application_info(&app),
            None,
        )?;
        let (gpu, family) = instance
            .enumerate_physical_devices()?
            .into_iter()
            .find_map(|gpu| {
                let p = instance.get_physical_device_properties(gpu);
                let name = CStr::from_ptr(p.device_name.as_ptr()).to_string_lossy();
                if p.api_version < vk::API_VERSION_1_3 || !name.to_lowercase().contains(&selector) {
                    return None;
                }
                let family = instance
                    .get_physical_device_queue_family_properties(gpu)
                    .iter()
                    .position(|q| {
                        q.queue_flags
                            .contains(vk::QueueFlags::COMPUTE | vk::QueueFlags::GRAPHICS)
                    })?;
                println!("Native Vulkan adapter {name}");
                Some((gpu, family as u32))
            })
            .ok_or("No matching Vulkan 1.3 graphics and compute adapter")?;
        let has_budget = instance
            .enumerate_device_extension_properties(gpu)?
            .iter()
            .any(|x| CStr::from_ptr(x.extension_name.as_ptr()) == ash::ext::memory_budget::NAME);
        let mut budget = vk::PhysicalDeviceMemoryBudgetPropertiesEXT::default();
        let mut props = vk::PhysicalDeviceMemoryProperties2::default();
        if has_budget {
            props = props.push_next(&mut budget);
        }
        instance.get_physical_device_memory_properties2(gpu, &mut props);
        let mem = props.memory_properties;
        for (i, heap) in mem.memory_heaps_as_slice().iter().enumerate() {
            if heap.flags.contains(vk::MemoryHeapFlags::DEVICE_LOCAL) {
                println!("Local heap {i} capacity {} MiB", heap.size >> 20);
                if has_budget {
                    println!(
                        "Process usage {} MiB, budget {} MiB",
                        budget.heap_usage[i] >> 20,
                        budget.heap_budget[i] >> 20
                    );
                }
            }
        }
        let queues = [vk::DeviceQueueCreateInfo::default()
            .queue_family_index(family)
            .queue_priorities(&[1.0])];
        let mut features = vk::PhysicalDeviceVulkan13Features::default().dynamic_rendering(true);
        let device = instance.create_device(
            gpu,
            &vk::DeviceCreateInfo::default()
                .queue_create_infos(&queues)
                .push_next(&mut features),
            None,
        )?;
        let queue = device.get_device_queue(family, 0);
        let buffer = device.create_buffer(
            &vk::BufferCreateInfo::default()
                .size(SIZE)
                .usage(vk::BufferUsageFlags::STORAGE_BUFFER | vk::BufferUsageFlags::TRANSFER_DST),
            None,
        )?;
        let req = device.get_buffer_memory_requirements(buffer);
        let ty = mem
            .memory_types_as_slice()
            .iter()
            .enumerate()
            .find(|(i, t)| {
                req.memory_type_bits & (1 << i) != 0
                    && t.property_flags.contains(
                        vk::MemoryPropertyFlags::HOST_VISIBLE
                            | vk::MemoryPropertyFlags::HOST_COHERENT,
                    )
            })
            .ok_or("No coherent readback memory")?
            .0;
        let allocation = device.allocate_memory(
            &vk::MemoryAllocateInfo::default()
                .allocation_size(req.size)
                .memory_type_index(ty as u32),
            None,
        )?;
        device.bind_buffer_memory(buffer, allocation, 0)?;
        let bindings = [vk::DescriptorSetLayoutBinding::default()
            .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
            .descriptor_count(1)
            .stage_flags(vk::ShaderStageFlags::COMPUTE)];
        let layouts = [device.create_descriptor_set_layout(
            &vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings),
            None,
        )?];
        let sizes = [vk::DescriptorPoolSize {
            ty: vk::DescriptorType::STORAGE_BUFFER,
            descriptor_count: 1,
        }];
        let pool = device.create_descriptor_pool(
            &vk::DescriptorPoolCreateInfo::default()
                .max_sets(1)
                .pool_sizes(&sizes),
            None,
        )?;
        let sets = device.allocate_descriptor_sets(
            &vk::DescriptorSetAllocateInfo::default()
                .descriptor_pool(pool)
                .set_layouts(&layouts),
        )?;
        let info = [vk::DescriptorBufferInfo::default()
            .buffer(buffer)
            .range(SIZE)];
        device.update_descriptor_sets(
            &[vk::WriteDescriptorSet::default()
                .dst_set(sets[0])
                .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
                .buffer_info(&info)],
            &[],
        );
        let layout = device.create_pipeline_layout(
            &vk::PipelineLayoutCreateInfo::default().set_layouts(&layouts),
            None,
        )?;
        let spirv = ash::util::read_spv(&mut Cursor::new(include_bytes!(concat!(
            env!("OUT_DIR"),
            "/check.comp.spv"
        ))))?;
        let shader = device
            .create_shader_module(&vk::ShaderModuleCreateInfo::default().code(&spirv), None)?;
        let stage = vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::COMPUTE)
            .module(shader)
            .name(c"main");
        let pipeline = device
            .create_compute_pipelines(
                vk::PipelineCache::null(),
                &[vk::ComputePipelineCreateInfo::default()
                    .layout(layout)
                    .stage(stage)],
                None,
            )
            .map_err(|(_, e)| e)?[0];
        let commands = device.create_command_pool(
            &vk::CommandPoolCreateInfo::default().queue_family_index(family),
            None,
        )?;
        let buffers = device.allocate_command_buffers(
            &vk::CommandBufferAllocateInfo::default()
                .command_pool(commands)
                .command_buffer_count(1),
        )?;
        let cmd = buffers[0];
        device.begin_command_buffer(cmd, &vk::CommandBufferBeginInfo::default())?;
        device.cmd_bind_pipeline(cmd, vk::PipelineBindPoint::COMPUTE, pipeline);
        device.cmd_bind_descriptor_sets(cmd, vk::PipelineBindPoint::COMPUTE, layout, 0, &sets, &[]);
        device.cmd_dispatch(cmd, WORDS / 64, 1, 1);
        let barrier = vk::MemoryBarrier::default()
            .src_access_mask(vk::AccessFlags::SHADER_WRITE)
            .dst_access_mask(vk::AccessFlags::HOST_READ);
        device.cmd_pipeline_barrier(
            cmd,
            vk::PipelineStageFlags::COMPUTE_SHADER,
            vk::PipelineStageFlags::HOST,
            vk::DependencyFlags::empty(),
            &[barrier],
            &[],
            &[],
        );
        device.end_command_buffer(cmd)?;
        let fence = device.create_fence(&vk::FenceCreateInfo::default(), None)?;
        device.queue_submit(
            queue,
            &[vk::SubmitInfo::default().command_buffers(&buffers)],
            fence,
        )?;
        device.wait_for_fences(&[fence], true, 10_000_000_000)?;
        let data = device
            .map_memory(allocation, 0, SIZE, vk::MemoryMapFlags::empty())?
            .cast::<u32>();
        let mismatch = (0..WORDS).find(|&i| {
            *data.add(i as usize) != (i.wrapping_mul(1664525).wrapping_add(1013904223) ^ 0x4f434541)
        });
        device.unmap_memory(allocation);
        graphics::draw(&device, &mem, queue, commands, buffer, allocation)?;
        device.destroy_fence(fence, None);
        device.destroy_command_pool(commands, None);
        device.destroy_pipeline(pipeline, None);
        device.destroy_shader_module(shader, None);
        device.destroy_pipeline_layout(layout, None);
        device.destroy_descriptor_pool(pool, None);
        device.destroy_descriptor_set_layout(layouts[0], None);
        device.destroy_buffer(buffer, None);
        device.free_memory(allocation, None);
        device.destroy_device(None);
        instance.destroy_instance(None);
        if let Some(i) = mismatch {
            return Err(format!("GPU readback mismatch at {i}").into());
        }
        println!("Verified {WORDS} compute results");
    }
    Ok(())
}
