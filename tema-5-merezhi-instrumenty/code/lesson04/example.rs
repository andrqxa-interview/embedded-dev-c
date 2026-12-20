// Урок 4. Комутатор, що вчиться: MAC-таблиця і VLAN.
// Порти 1, 2 - VLAN 10 (керування: станція, польотний контролер),
// порти 3, 4 - VLAN 20 (відео: камера, відеоприймач).
// Збірка: rustc --edition 2024 example.rs && ./example

const MAX_PORTS: usize = 8;
const BROADCAST: &str = "ff:ff:ff:ff:ff:ff";

struct MacEntry {
    vlan: u16,
    mac: String,
    port: usize,
}

struct Switch {
    port_vlan: [u16; MAX_PORTS + 1], // VLAN кожного порту; 0 - порт не використовується
    table: Vec<MacEntry>,            // вивчені адреси: (VLAN, MAC) -> порт
}

impl Switch {
    fn new() -> Self {
        Switch {
            port_vlan: [0; MAX_PORTS + 1],
            table: Vec::new(),
        }
    }

    // Знайти запис (vlan, mac) у таблиці.
    fn find(&mut self, vlan: u16, mac: &str) -> Option<&mut MacEntry> {
        self.table
            .iter_mut()
            .find(|e| e.vlan == vlan && e.mac == mac)
    }

    // Кадр прийшов на in_port. Повертає порти, куди його відправити.
    fn receive(&mut self, in_port: usize, src: &str, dst: &str) -> Vec<usize> {
        let vlan = self.port_vlan[in_port];

        // 1. вчимося: src живе за портом in_port
        match self.find(vlan, src) {
            Some(e) => e.port = in_port,
            None => self.table.push(MacEntry {
                vlan,
                mac: src.to_string(),
                port: in_port,
            }),
        }

        // 2. адресат відомий - тільки туди (або нікуди, якщо він за тим самим портом)
        if dst != BROADCAST {
            if let Some(known) = self.find(vlan, dst) {
                return if known.port == in_port {
                    vec![]
                } else {
                    vec![known.port]
                };
            }
        }
        // 3. невідомий або broadcast - усім портам ЦЬОГО VLAN, крім вхідного
        (1..=MAX_PORTS)
            .filter(|&p| p != in_port && self.port_vlan[p] == vlan)
            .collect()
    }

    fn print_table(&mut self) {
        // за VLAN, потім за MAC: кортежі порівнюються поелементно
        self.table
            .sort_by(|a, b| (a.vlan, &a.mac).cmp(&(b.vlan, &b.mac)));
        println!("MAC-таблиця:\n  VLAN  MAC                 порт");
        for e in &self.table {
            println!("  {}    {}   {}", e.vlan, e.mac, e.port);
        }
    }
}

fn send_frame(sw: &mut Switch, what: &str, in_port: usize, src: &str, dst: &str) {
    let out = sw.receive(in_port, src, dst);
    let ports: Vec<String> = out.iter().map(|p| p.to_string()).collect();
    let target = if ports.is_empty() {
        "нікуди".to_string()
    } else {
        ports.join(", ")
    };
    println!("{what} (порт {in_port}) -> {target}");
}

fn main() {
    let gcs = "02:00:00:00:00:01";
    let fc = "02:00:00:00:00:02";
    let cam = "02:00:00:00:00:03";
    let vrx = "02:00:00:00:00:04";

    let mut sw = Switch::new();
    sw.port_vlan[1] = 10;
    sw.port_vlan[2] = 10;
    sw.port_vlan[3] = 20;
    sw.port_vlan[4] = 20;
    sw.port_vlan[5] = 10; // вільний порт у VLAN 10

    send_frame(&mut sw, "станція -> контролер (перший кадр)", 1, gcs, fc);
    send_frame(&mut sw, "контролер -> станція (відповідь)  ", 2, fc, gcs);
    send_frame(&mut sw, "станція -> контролер (знову)      ", 1, gcs, fc);
    send_frame(
        &mut sw,
        "камера -> broadcast (ARP)         ",
        3,
        cam,
        BROADCAST,
    );
    send_frame(&mut sw, "відеоприймач -> камера            ", 4, vrx, cam);
    send_frame(&mut sw, "станція -> камера (інший VLAN!)   ", 1, gcs, cam);
    println!();
    sw.print_table();
}
