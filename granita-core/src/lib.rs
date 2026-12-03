use smithay_client_toolkit::{
    compositor::{CompositorHandler, CompositorState},
    delegate_registry,
    registry::{ProvidesRegistryState, RegistryState},
    registry_handlers,
    shell::wlr_layer::{LayerShell, LayerShellHandler},
    shm::{Shm, ShmHandler},
};
use wayland_client::{
    Connection, QueueHandle,
    globals::{BindError, GlobalList, registry_queue_init},
};

pub fn main(conn: Connection) {
    let (globals, mut event_queue) = registry_queue_init::<Dummy>(&conn).unwrap();

    let qh = event_queue.handle();

    let mut dummy = Dummy::new(&globals, &qh).expect("Could not bind to a required protocol");

    loop {
        event_queue
            .blocking_dispatch(&mut dummy)
            .expect("Could not dispatch to event queue");

        if dummy.exit {
            break;
        }
    }
}

struct Dummy {
    registry_state: RegistryState,
    compositor: CompositorState,
    shm: Shm,
    layer_shell: LayerShell,

    exit: bool,
    first: bool,
}

impl Dummy {
    fn new(globals: &GlobalList, qh: &QueueHandle<Self>) -> Result<Self, BindError> {
        let layer_shell = LayerShell::bind(globals, qh)?;

        Ok(Self {
            registry_state: RegistryState::new(globals),
            compositor: CompositorState::bind(globals, qh)?,
            shm: Shm::bind(globals, qh)?,
            layer_shell,

            exit: false,
            first: true,
        })
    }
}

impl CompositorHandler for Dummy {
    fn scale_factor_changed(
        &mut self,
        conn: &Connection,
        qh: &QueueHandle<Self>,
        surface: &wayland_client::protocol::wl_surface::WlSurface,
        new_factor: i32,
    ) {
        todo!()
    }

    fn transform_changed(
        &mut self,
        conn: &Connection,
        qh: &QueueHandle<Self>,
        surface: &wayland_client::protocol::wl_surface::WlSurface,
        new_transform: wayland_client::protocol::wl_output::Transform,
    ) {
        todo!()
    }

    fn frame(
        &mut self,
        conn: &Connection,
        qh: &QueueHandle<Self>,
        surface: &wayland_client::protocol::wl_surface::WlSurface,
        time: u32,
    ) {
        todo!()
    }

    fn surface_enter(
        &mut self,
        conn: &Connection,
        qh: &QueueHandle<Self>,
        surface: &wayland_client::protocol::wl_surface::WlSurface,
        output: &wayland_client::protocol::wl_output::WlOutput,
    ) {
        todo!()
    }

    fn surface_leave(
        &mut self,
        conn: &Connection,
        qh: &QueueHandle<Self>,
        surface: &wayland_client::protocol::wl_surface::WlSurface,
        output: &wayland_client::protocol::wl_output::WlOutput,
    ) {
        todo!()
    }
}

impl ShmHandler for Dummy {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.shm
    }
}

impl LayerShellHandler for Dummy {
    fn closed(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _layer: &smithay_client_toolkit::shell::wlr_layer::LayerSurface,
    ) {
        self.exit = true;
    }

    fn configure(
        &mut self,
        conn: &Connection,
        qh: &QueueHandle<Self>,
        layer: &smithay_client_toolkit::shell::wlr_layer::LayerSurface,
        configure: smithay_client_toolkit::shell::wlr_layer::LayerSurfaceConfigure,
        serial: u32,
    ) {
        if self.first {
            self.first = false;
        }
    }
}

delegate_registry!(Dummy);

impl ProvidesRegistryState for Dummy {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry_state
    }

    registry_handlers![];
}

smithay_client_toolkit::delegate_dispatch2!(Dummy);
