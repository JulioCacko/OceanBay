// SPDX-License-Identifier: GPL-3.0-or-later
use ash::{Device, vk};
use std::{error::Error, io::Cursor};

/// Safety: all handles belong to this device. The caller has finished reading
/// the coherent 16 KiB buffer, and owns the command pool until this returns.
pub(super) unsafe fn draw(
    d: &Device,
    mem: &vk::PhysicalDeviceMemoryProperties,
    queue: vk::Queue,
    pool: vk::CommandPool,
    buffer: vk::Buffer,
    readback: vk::DeviceMemory,
) -> Result<(), Box<dyn Error>> {
    unsafe {
        let format = vk::Format::R8G8B8A8_UNORM;
        let extent = vk::Extent3D {
            width: 64,
            height: 64,
            depth: 1,
        };
        let range = vk::ImageSubresourceRange::default()
            .aspect_mask(vk::ImageAspectFlags::COLOR)
            .level_count(1)
            .layer_count(1);
        let image = d.create_image(
            &vk::ImageCreateInfo::default()
                .image_type(vk::ImageType::TYPE_2D)
                .format(format)
                .extent(extent)
                .mip_levels(1)
                .array_layers(1)
                .samples(vk::SampleCountFlags::TYPE_1)
                .usage(vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::TRANSFER_SRC),
            None,
        )?;
        let req = d.get_image_memory_requirements(image);
        let ty = mem
            .memory_types_as_slice()
            .iter()
            .enumerate()
            .find(|(i, t)| {
                req.memory_type_bits & (1 << i) != 0
                    && t.property_flags
                        .contains(vk::MemoryPropertyFlags::DEVICE_LOCAL)
            })
            .ok_or("No local image memory")?
            .0;
        let storage = d.allocate_memory(
            &vk::MemoryAllocateInfo::default()
                .allocation_size(req.size)
                .memory_type_index(ty as u32),
            None,
        )?;
        d.bind_image_memory(image, storage, 0)?;
        let view = d.create_image_view(
            &vk::ImageViewCreateInfo::default()
                .image(image)
                .view_type(vk::ImageViewType::TYPE_2D)
                .format(format)
                .subresource_range(range),
            None,
        )?;
        let module = |bytes: &[u8]| -> Result<_, Box<dyn Error>> {
            let code = ash::util::read_spv(&mut Cursor::new(bytes))?;
            Ok(d.create_shader_module(&vk::ShaderModuleCreateInfo::default().code(&code), None)?)
        };
        let vs = module(include_bytes!(concat!(env!("OUT_DIR"), "/check.vert.spv")))?;
        let fs = module(include_bytes!(concat!(env!("OUT_DIR"), "/check.frag.spv")))?;
        let stage = vk::PipelineShaderStageCreateInfo::default().name(c"main");
        let stages = [
            stage.stage(vk::ShaderStageFlags::VERTEX).module(vs),
            stage.stage(vk::ShaderStageFlags::FRAGMENT).module(fs),
        ];
        let layout = d.create_pipeline_layout(&vk::PipelineLayoutCreateInfo::default(), None)?;
        let area = vk::Rect2D::default().extent(vk::Extent2D {
            width: 64,
            height: 64,
        });
        let viewports = [vk::Viewport::default().width(64.).height(64.).max_depth(1.)];
        let scissors = [area];
        let vp = vk::PipelineViewportStateCreateInfo::default()
            .viewports(&viewports)
            .scissors(&scissors);
        let vertex = vk::PipelineVertexInputStateCreateInfo::default();
        let assembly = vk::PipelineInputAssemblyStateCreateInfo::default()
            .topology(vk::PrimitiveTopology::TRIANGLE_LIST);
        let raster = vk::PipelineRasterizationStateCreateInfo::default().line_width(1.);
        let samples = vk::PipelineMultisampleStateCreateInfo::default()
            .rasterization_samples(vk::SampleCountFlags::TYPE_1);
        let channels = [vk::PipelineColorBlendAttachmentState::default()
            .color_write_mask(vk::ColorComponentFlags::RGBA)];
        let blend = vk::PipelineColorBlendStateCreateInfo::default().attachments(&channels);
        let formats = [format];
        let mut rendering =
            vk::PipelineRenderingCreateInfo::default().color_attachment_formats(&formats);
        let desc = vk::GraphicsPipelineCreateInfo::default()
            .push_next(&mut rendering)
            .stages(&stages)
            .layout(layout)
            .vertex_input_state(&vertex)
            .input_assembly_state(&assembly)
            .viewport_state(&vp)
            .rasterization_state(&raster)
            .multisample_state(&samples)
            .color_blend_state(&blend);
        let pipeline = d
            .create_graphics_pipelines(vk::PipelineCache::null(), &[desc], None)
            .map_err(|(_, e)| e)?[0];
        let buffers = d.allocate_command_buffers(
            &vk::CommandBufferAllocateInfo::default()
                .command_pool(pool)
                .command_buffer_count(1),
        )?;
        let cmd = buffers[0];
        d.begin_command_buffer(cmd, &vk::CommandBufferBeginInfo::default())?;
        let barrier = vk::ImageMemoryBarrier::default()
            .image(image)
            .subresource_range(range)
            .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED);
        let color = vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL;
        let transfer = vk::ImageLayout::TRANSFER_SRC_OPTIMAL;
        d.cmd_pipeline_barrier(
            cmd,
            vk::PipelineStageFlags::TOP_OF_PIPE,
            vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT,
            vk::DependencyFlags::empty(),
            &[],
            &[],
            &[barrier
                .new_layout(color)
                .dst_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE)],
        );
        let attachments = [vk::RenderingAttachmentInfo::default()
            .image_view(view)
            .image_layout(color)
            .load_op(vk::AttachmentLoadOp::DONT_CARE)
            .store_op(vk::AttachmentStoreOp::STORE)];
        d.cmd_begin_rendering(
            cmd,
            &vk::RenderingInfo::default()
                .render_area(area)
                .layer_count(1)
                .color_attachments(&attachments),
        );
        d.cmd_bind_pipeline(cmd, vk::PipelineBindPoint::GRAPHICS, pipeline);
        d.cmd_draw(cmd, 3, 1, 0, 0);
        d.cmd_end_rendering(cmd);
        d.cmd_pipeline_barrier(
            cmd,
            vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT,
            vk::PipelineStageFlags::TRANSFER,
            vk::DependencyFlags::empty(),
            &[],
            &[],
            &[barrier
                .old_layout(color)
                .new_layout(transfer)
                .src_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE)
                .dst_access_mask(vk::AccessFlags::TRANSFER_READ)],
        );
        let region = vk::BufferImageCopy::default()
            .image_subresource(
                vk::ImageSubresourceLayers::default()
                    .aspect_mask(vk::ImageAspectFlags::COLOR)
                    .layer_count(1),
            )
            .image_extent(extent);
        d.cmd_copy_image_to_buffer(cmd, image, transfer, buffer, &[region]);
        d.cmd_pipeline_barrier(
            cmd,
            vk::PipelineStageFlags::TRANSFER,
            vk::PipelineStageFlags::HOST,
            vk::DependencyFlags::empty(),
            &[vk::MemoryBarrier::default()
                .src_access_mask(vk::AccessFlags::TRANSFER_WRITE)
                .dst_access_mask(vk::AccessFlags::HOST_READ)],
            &[],
            &[],
        );
        d.end_command_buffer(cmd)?;
        let fence = d.create_fence(&vk::FenceCreateInfo::default(), None)?;
        d.queue_submit(
            queue,
            &[vk::SubmitInfo::default().command_buffers(&buffers)],
            fence,
        )?;
        d.wait_for_fences(&[fence], true, 10_000_000_000)?;
        let pixels = d
            .map_memory(readback, 0, super::SIZE, vk::MemoryMapFlags::empty())?
            .cast::<[u8; 4]>();
        let mismatch = (0..4096).find(|&i| {
            *pixels.add(i)
                != [
                    if i % 64 < 32 { 255 } else { 0 },
                    if i / 64 < 32 { 255 } else { 0 },
                    0,
                    255,
                ]
        });
        d.unmap_memory(readback);
        d.destroy_fence(fence, None);
        d.destroy_pipeline(pipeline, None);
        d.destroy_pipeline_layout(layout, None);
        d.destroy_shader_module(vs, None);
        d.destroy_shader_module(fs, None);
        d.destroy_image_view(view, None);
        d.destroy_image(image, None);
        d.free_memory(storage, None);
        if let Some(i) = mismatch {
            return Err(format!("Graphics mismatch at pixel {i}").into());
        }
        println!("Verified 4096 offscreen RGBA pixels");
    }
    Ok(())
}
