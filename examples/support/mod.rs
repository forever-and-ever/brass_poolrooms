use std::{
    cell::RefCell,
    sync::{Arc, Mutex, MutexGuard},
};

use anyhow::{Context as _, Result};
#[cfg(target_arch = "wasm32")]
use brass_poolrooms::egui_wgpu::WgpuSetup;
use brass_poolrooms::{
    chrome, egui,
    egui_wgpu::{RenderState, RendererOptions, ScreenDescriptor, WgpuConfiguration},
    water::{Domain, Engine, Floor, Surface, Wetness},
};
#[cfg(target_arch = "wasm32")]
use egui_winit_wasm as egui_winit;
use web_time::Instant;
#[cfg(not(target_arch = "wasm32"))]
use winit::dpi::LogicalSize;
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::{StartCause, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy},
    window::{Window, WindowAttributes, WindowId},
};

pub trait Gallery {
    const TITLE: &'static str;
    const SIZE: [f64; 2];

    fn install(&self, _ctx: &egui::Context) {}

    fn ui(&mut self, ui: &mut egui::Ui, water: &mut Surface);
}

thread_local! {
    /// The address this gallery was last sent to and has not yet taken.
    static SUMMONS: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// The address the Atelier's shell last sent this gallery to, once: on the
/// web the fragment of its own location, natively its first argument. A
/// gallery never sent anywhere finds its own way.
#[allow(
    dead_code,
    reason = "only a gallery that holds more than one page answers a summons"
)]
pub fn summons() -> Option<String> {
    SUMMONS.take()
}

#[cfg(not(target_arch = "wasm32"))]
fn heed_summons(_ctx: &egui::Context) {
    SUMMONS.set(std::env::args().nth(1));
}

#[cfg(target_arch = "wasm32")]
fn heed_summons(ctx: &egui::Context) {
    use wasm_bindgen::{JsCast as _, closure::Closure};

    let Some(window) = web_sys::window() else {
        return;
    };
    let location = window.location();
    let read = move || {
        location
            .hash()
            .ok()
            .map(|hash| hash.trim_start_matches('#').to_owned())
            .filter(|address| !address.is_empty())
    };
    SUMMONS.set(read());
    let ctx = ctx.clone();
    let heard = Closure::<dyn FnMut()>::new(move || {
        SUMMONS.set(read());
        ctx.request_repaint();
    });
    let _listening =
        window.add_event_listener_with_callback("hashchange", heard.as_ref().unchecked_ref());
    // The listener lives as long as the page that holds it.
    heard.forget();
}

enum Spark {
    Repaint,
    #[cfg(target_arch = "wasm32")]
    Forged(std::result::Result<Box<Rig>, String>),
}

type Alarm = Arc<Mutex<Option<Instant>>>;

pub fn run(app: impl Gallery + 'static) -> Result<()> {
    #[cfg(target_arch = "wasm32")]
    console_error_panic_hook::set_once();
    let ctx = egui::Context::default();
    chrome::install(&ctx);
    app.install(&ctx);
    heed_summons(&ctx);
    let event_loop = EventLoop::<Spark>::with_user_event()
        .build()
        .context("build gallery event loop")?;
    event_loop.set_control_flow(ControlFlow::Wait);
    let alarm = Alarm::default();
    let proxy = event_loop.create_proxy();
    arm_repaints(&ctx, alarm.clone(), proxy.clone());
    let boiler = Boiler {
        ctx,
        app,
        water: Surface::new(Wetness::Wet),
        alarm,
        rig: None,
        #[cfg(target_arch = "wasm32")]
        proxy,
        #[cfg(target_arch = "wasm32")]
        forging: false,
        #[cfg(target_arch = "wasm32")]
        proven: false,
    };
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut boiler = boiler;
        event_loop
            .run_app(&mut boiler)
            .context("run gallery event loop")
    }
    #[cfg(target_arch = "wasm32")]
    {
        use winit::platform::web::EventLoopExtWebSys as _;
        event_loop.spawn_app(boiler);
        Ok(())
    }
}

fn arm_repaints(ctx: &egui::Context, alarm: Alarm, proxy: EventLoopProxy<Spark>) {
    ctx.set_request_repaint_callback(move |info| {
        advance_alarm(&alarm, Instant::now() + info.delay);
        let _woken = proxy.send_event(Spark::Repaint);
    });
}

fn advance_alarm(alarm: &Alarm, when: Instant) {
    let mut alarm = lock_alarm(alarm);
    if alarm.is_none_or(|set| when < set) {
        *alarm = Some(when);
    }
}

fn lock_alarm(alarm: &Alarm) -> MutexGuard<'_, Option<Instant>> {
    match alarm.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

struct Boiler<A> {
    ctx: egui::Context,
    app: A,
    water: Surface,
    alarm: Alarm,
    rig: Option<Rig>,
    #[cfg(target_arch = "wasm32")]
    proxy: EventLoopProxy<Spark>,
    #[cfg(target_arch = "wasm32")]
    forging: bool,
    #[cfg(target_arch = "wasm32")]
    proven: bool,
}

impl<A: Gallery> Boiler<A> {
    fn paint(&mut self, event_loop: &ActiveEventLoop) {
        let Some(rig) = self.rig.as_mut() else {
            return;
        };
        let raw_input = rig.input.take_egui_input(&rig.window);
        let mut output = self.ctx.run_ui(raw_input, |ui| {
            let basin = ui.max_rect();
            self.water.begin(Domain::basin(basin));
            self.water.set_floor(Some(Floor::shallow(basin)));
            self.app.ui(ui, &mut self.water);
        });
        rig.input.handle_platform_output_with_event_loop(
            &rig.window,
            event_loop,
            output.platform_output,
        );
        let primitives = self.ctx.tessellate(output.shapes, output.pixels_per_point);
        let tooltip_rects = tooltip_rects(&self.ctx);
        let water = self
            .water
            .frame(&self.ctx, output.pixels_per_point, &tooltip_rects, None);
        if water.wants_repaint() {
            rig.window.request_redraw();
        }
        let _presented = rig.render(
            &primitives,
            &mut output.textures_delta,
            output.pixels_per_point,
            &water,
        );
        #[cfg(target_arch = "wasm32")]
        if _presented && !self.proven {
            self.proven = true;
            signal("ready", "Poolrooms WebGPU is live");
        }
        if let Some(viewport) = output.viewport_output.get(&egui::ViewportId::ROOT) {
            if viewport.repaint_delay.is_zero() {
                rig.window.request_redraw();
            } else if let Some(when) = Instant::now().checked_add(viewport.repaint_delay) {
                advance_alarm(&self.alarm, when);
            }
        }
    }

    fn tend_alarm(&self) {
        let Some(rig) = &self.rig else {
            return;
        };
        let mut alarm = lock_alarm(&self.alarm);
        if alarm.is_some_and(|when| when <= Instant::now()) {
            *alarm = None;
            rig.window.request_redraw();
        }
    }
}

fn tooltip_rects(ctx: &egui::Context) -> Vec<egui::Rect> {
    ctx.memory(|memory| {
        memory
            .layer_ids()
            .filter(|layer| layer.order == egui::Order::Tooltip && memory.areas().is_visible(layer))
            .filter_map(|layer| memory.area_rect(layer.id))
            .filter(egui::Rect::is_positive)
            .collect()
    })
}

impl<A: Gallery> ApplicationHandler<Spark> for Boiler<A> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            if self.rig.is_some() {
                return;
            }
            match Cradle::new::<A>(event_loop, &self.ctx)
                .and_then(|cradle| pollster::block_on(cradle.forge()))
            {
                Ok(rig) => self.rig = Some(rig),
                Err(err) => {
                    eprintln!("could not raise widget gallery: {err:#}");
                    event_loop.exit();
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            if self.rig.is_some() || self.forging {
                return;
            }
            match Cradle::new::<A>(event_loop, &self.ctx) {
                Ok(cradle) => {
                    self.forging = true;
                    let proxy = self.proxy.clone();
                    wasm_bindgen_futures::spawn_local(async move {
                        let result = cradle
                            .forge()
                            .await
                            .map(Box::new)
                            .map_err(|err| format!("{err:#}"));
                        let _sent = proxy.send_event(Spark::Forged(result));
                    });
                }
                Err(err) => {
                    self.forging = true;
                    signal("failed", &format!("Could not create canvas: {err:#}"));
                }
            }
        }
    }

    fn new_events(&mut self, _event_loop: &ActiveEventLoop, cause: StartCause) {
        if matches!(cause, StartCause::ResumeTimeReached { .. }) {
            self.tend_alarm();
        }
    }

    fn user_event(&mut self, _event_loop: &ActiveEventLoop, event: Spark) {
        match event {
            Spark::Repaint => self.tend_alarm(),
            #[cfg(target_arch = "wasm32")]
            Spark::Forged(result) => {
                self.forging = false;
                match result {
                    Ok(rig) => {
                        rig.window.request_redraw();
                        self.rig = Some(*rig);
                    }
                    Err(err) => {
                        self.forging = true;
                        signal("failed", &format!("Could not start WebGPU: {err}"));
                    }
                }
            }
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match &event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
                return;
            }
            WindowEvent::RedrawRequested => {
                self.paint(event_loop);
                return;
            }
            WindowEvent::Resized(size) => {
                if let Some(rig) = &mut self.rig {
                    rig.resize(*size);
                }
            }
            _ => {}
        }
        let Some(rig) = &mut self.rig else {
            return;
        };
        #[cfg(target_arch = "wasm32")]
        match &event {
            WindowEvent::HoveredFile(path) => {
                rig.input
                    .egui_input_mut()
                    .hovered_files
                    .push(egui::HoveredFile {
                        path: Some(path.clone()),
                        ..Default::default()
                    });
                rig.window.request_redraw();
                return;
            }
            WindowEvent::HoveredFileCancelled | WindowEvent::DroppedFile(_) => {
                rig.input.egui_input_mut().hovered_files.clear();
                rig.window.request_redraw();
                return;
            }
            _ => {}
        }
        let response = rig.input.on_window_event(&rig.window, &event);
        if response.repaint {
            rig.window.request_redraw();
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.tend_alarm();
        event_loop.set_control_flow(match *lock_alarm(&self.alarm) {
            Some(when) => ControlFlow::WaitUntil(when),
            None => ControlFlow::Wait,
        });
    }
}

struct Rig {
    window: Arc<Window>,
    input: egui_winit::State,
    surface: wgpu::Surface<'static>,
    gpu: RenderState,
    config: wgpu::SurfaceConfiguration,
    water: Engine,
}

struct Cradle {
    window: Arc<Window>,
    input: egui_winit::State,
}

impl Cradle {
    fn new<A: Gallery>(event_loop: &ActiveEventLoop, ctx: &egui::Context) -> Result<Self> {
        let attributes = WindowAttributes::default().with_title(A::TITLE);
        #[cfg(not(target_arch = "wasm32"))]
        let attributes = {
            let [width, height] = A::SIZE;
            attributes.with_inner_size(LogicalSize::new(width, height))
        };
        #[cfg(target_arch = "wasm32")]
        let _design_size = A::SIZE;
        #[cfg(target_arch = "wasm32")]
        let attributes = {
            use wasm_bindgen::JsCast as _;
            use winit::platform::web::WindowAttributesExtWebSys as _;

            let canvas = web_sys::window()
                .and_then(|window| window.document())
                .and_then(|document| document.get_element_by_id("poolrooms"))
                .and_then(|element| element.dyn_into::<web_sys::HtmlCanvasElement>().ok())
                .context("missing #poolrooms canvas")?;
            attributes
                .with_canvas(Some(canvas))
                .with_focusable(true)
                .with_prevent_default(true)
        };
        let window = Arc::new(
            event_loop
                .create_window(attributes)
                .context("create gallery window")?,
        );
        let input = egui_winit::State::new(
            ctx.clone(),
            egui::ViewportId::ROOT,
            window.as_ref(),
            Some(window.scale_factor() as f32),
            window.theme(),
            None,
        );
        Ok(Self { window, input })
    }

    async fn forge(self) -> Result<Rig> {
        let Self { window, mut input } = self;
        let configuration = WgpuConfiguration::default();
        #[cfg(target_arch = "wasm32")]
        let configuration = {
            let mut configuration = configuration;
            if let WgpuSetup::CreateNew(setup) = &mut configuration.wgpu_setup {
                setup.instance_descriptor.backends = wgpu::Backends::BROWSER_WEBGPU;
            }
            configuration
        };
        let instance = configuration.wgpu_setup.new_instance().await;
        let surface = instance
            .create_surface(window.clone())
            .context("create gallery surface")?;
        let gpu = RenderState::create(
            &configuration,
            &instance,
            Some(&surface),
            RendererOptions::default(),
        )
        .await
        .context("create gallery wgpu state")?;
        input.set_max_texture_side(gpu.device.limits().max_texture_dimension_2d as usize);
        let size = window.inner_size();
        let mut config = surface
            .get_default_config(&gpu.adapter, size.width.max(1), size.height.max(1))
            .context("gallery surface unsupported by adapter")?;
        config.format = gpu.target_format;
        config.present_mode = wgpu::PresentMode::AutoVsync;
        config.view_formats = vec![gpu.target_format];
        surface.configure(&gpu.device, &config);
        let mut water = Engine::new(&gpu.device, gpu.target_format);
        water.resize(&gpu.device, config.width, config.height);
        Ok(Rig {
            window,
            input,
            surface,
            gpu,
            config,
            water,
        })
    }
}

impl Rig {
    fn resize(&mut self, size: PhysicalSize<u32>) {
        if size.width == 0 || size.height == 0 {
            return;
        }
        self.config.width = size.width;
        self.config.height = size.height;
        self.surface.configure(&self.gpu.device, &self.config);
        self.water.resize(&self.gpu.device, size.width, size.height);
    }

    fn render(
        &mut self,
        primitives: &[egui::ClippedPrimitive],
        delta: &mut egui::TexturesDelta,
        pixels_per_point: f32,
        water: &brass_poolrooms::water::Frame,
    ) -> bool {
        let screen = ScreenDescriptor {
            size_in_pixels: [self.config.width, self.config.height],
            pixels_per_point,
        };
        let mut encoder = self
            .gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("widget-gallery"),
            });
        let user_commands = {
            let mut renderer = self.gpu.renderer.write();
            for (id, image_deltas) in &delta.set {
                for image_delta in image_deltas {
                    renderer.update_texture(&self.gpu.device, &self.gpu.queue, *id, image_delta);
                }
            }
            renderer.update_buffers(
                &self.gpu.device,
                &self.gpu.queue,
                &mut encoder,
                primitives,
                &screen,
            )
        };
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame)
            | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            wgpu::CurrentSurfaceTexture::Timeout => {
                self.window.request_redraw();
                delta.clear();
                return false;
            }
            wgpu::CurrentSurfaceTexture::Occluded => {
                delta.clear();
                return false;
            }
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(&self.gpu.device, &self.config);
                self.window.request_redraw();
                delta.clear();
                return false;
            }
            wgpu::CurrentSurfaceTexture::Validation => {
                eprintln!("gallery surface texture validation failure");
                delta.clear();
                return false;
            }
        };
        let surface_view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        if water.dry() {
            self.water.becalm(&self.gpu.queue);
        }
        let wet = water.live() && self.water.scene_view().is_some();
        {
            let target = if wet {
                self.water.scene_view().unwrap_or(&surface_view)
            } else {
                &surface_view
            };
            let mut pass = encoder
                .begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("widget-gallery-egui"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: target,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                        depth_slice: None,
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                })
                .forget_lifetime();
            self.gpu
                .renderer
                .read()
                .render(&mut pass, primitives, &screen);
        }
        if wet {
            self.water.compose(
                &self.gpu.device,
                &self.gpu.queue,
                &mut encoder,
                &surface_view,
                water,
            );
        }
        let _submission = self
            .gpu
            .queue
            .submit(user_commands.into_iter().chain([encoder.finish()]));
        if self
            .water
            .after_submit(&self.gpu.device, &self.gpu.queue, water)
        {
            self.window.request_redraw();
        }
        self.window.pre_present_notify();
        self.gpu.queue.present(frame);
        let mut renderer = self.gpu.renderer.write();
        for id in &delta.free {
            renderer.free_texture(id);
        }
        delta.clear();
        true
    }
}

#[cfg(target_arch = "wasm32")]
fn signal(state: &str, message: &str) {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    if let Some(root) = document.document_element() {
        let _marked = root.set_attribute("data-poolrooms", state);
    }
    if let Some(status) = document.get_element_by_id("status") {
        status.set_text_content(Some(message));
    }
    if state == "failed" {
        web_sys::console::error_1(&message.into());
    }
}
