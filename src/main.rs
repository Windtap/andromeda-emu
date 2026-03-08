use eframe::egui;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};

struct AndromedaApp {
    qemu_child: Arc<Mutex<Option<Child>>>,
    status: String,
}

impl AndromedaApp {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            qemu_child: Arc::new(Mutex::new(None)),
            status: "Ready".to_string(),
        }
    }

    fn start_qemu(&mut self) {
        let qemu_child_arc = self.qemu_child.clone();
        
        let system_path = "/home/faded/Andromeda/andromeda-emu/roms/system.qcow2";
        let data_path = "/home/faded/Andromeda/andromeda-emu/roms/data.qcow2";
        let sdcard_path = "/home/faded/Andromeda/andromeda-emu/roms/sdcard.qcow2";
        let qemu_bin = "/home/faded/Andromeda/qemu-install/bin/qemu-system-x86_64";

        let child = Command::new(qemu_bin)
            .args([
                "-enable-kvm",
                "-m", "4G",
                "-smp", "4",
                "-cpu", "host",
                // Наше кастомное устройство fastpipe
                "-device", "fastpipe",
                // Используем virtio-vga-gl для поддержки virgl в современных версиях QEMU
                "-device", "virtio-vga-gl",
                "-display", "gtk,gl=on",
                "-drive", &format!("file={},if=ide,index=0,format=qcow2", system_path),
                "-drive", &format!("file={},if=ide,index=1,format=qcow2", data_path),
                "-drive", &format!("file={},if=ide,index=2,format=qcow2", sdcard_path),
                "-device", "virtio-mouse-pci",
                "-device", "virtio-keyboard-pci",
                "-net", "nic,model=virtio",
                "-net", "user",
                "-serial", "mon:stdio",
                // Убираем -append, так как он требует -kernel. 
                // Параметры должны быть внутри образа или передаваться через GRUB/Syslinux в образе.
            ])
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .spawn();

        match child {
            Ok(c) => {
                let mut lock = qemu_child_arc.lock().unwrap();
                *lock = Some(c);
                self.status = "Running".to_string();
            }
            Err(e) => {
                self.status = format!("Error: {}", e);
            }
        }
    }
}

impl eframe::App for AndromedaApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::SidePanel::right("side_panel").show(ctx, |ui| {
            ui.heading("Andromeda Emu");
            ui.separator();
            ui.label(format!("Status: {}", self.status));

            if ui.button("Start Emulator").clicked() {
                self.start_qemu();
            }

            if ui.button("Kill Emulator").clicked() {
                let mut lock = self.qemu_child.lock().unwrap();
                if let Some(mut child) = lock.take() {
                    let _ = child.kill();
                    self.status = "Stopped".to_string();
                }
            }
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.centered_and_justified(|ui| {
                ui.label("Emulator Window Placeholder\n(QEMU window will pop up separately for now)");
            });
        });
    }
}

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([800.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Andromeda Emulator",
        options,
        Box::new(|cc| Box::new(AndromedaApp::new(cc))),
    )
}
