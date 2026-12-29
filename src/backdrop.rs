//! Keep the file list opaque when Windows resizes or restores the window.
pub fn renderer() -> eframe::WgpuConfiguration {
    // Let DX12 prepare the next frame while Windows displays this one.
    let mut config = eframe::WgpuConfiguration {
        surface: eframe::SurfaceConfig::HIGH_THROUGHPUT,
        ..Default::default()
    };
    if let eframe::egui_wgpu::WgpuSetup::CreateNew(setup) = &mut config.wgpu_setup {
        setup.instance_descriptor.backends = wgpu::Backends::DX12;
        setup
            .instance_descriptor
            .backend_options
            .dx12
            .presentation_system = wgpu::Dx12SwapchainKind::DxgiFromHwnd;
        setup.power_preference = wgpu::PowerPreference::LowPower;
        // Finch renders an atlas and a small set of UI buffers. Avoid reserving
        // large graphics heaps for a window that draws only a few textures.
        let descriptor = setup.device_descriptor.clone();
        setup.device_descriptor = std::sync::Arc::new(move |adapter| {
            let mut device = descriptor(adapter);
            device.memory_hints = wgpu::MemoryHints::MemoryUsage;
            device.required_limits.max_non_sampler_bindings = 4096;
            device
        });
    }
    config
}
