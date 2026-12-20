use std::error::Error;
use std::fs;

use eframe::egui;
use rand::seq::{IndexedRandom, SliceRandom};

const SCIEZKA_TEMP: &str = "bases/quiz.csv";
const SCIEZKA: &str = "bases";
const LITERY: [char; 6] = ['a', 'b', 'c', 'd', 'e', 'f'];

#[derive(Clone)]
struct Pytanie {
    tresc: String,
    odpowiedzi: [String; 6],
    poprawna: usize, // indeks 0..6
}

enum Ekran {
    Menu,
    Start,
    Quiz,
    Wynik,
}

struct PogromcaBaz {
    wybrana_baza: Vec<Pytanie>,
    blad: Option<String>,
    ekran: Ekran,
    ile: usize,
    wybrane: Vec<Pytanie>,
    numer: usize,
    wybor: Option<usize>, // Some = na bieżące pytanie już odpowiedziano
    niepoprawne: Vec<(Pytanie, usize)>, // pytanie i udzielona odpowiedź
}

fn wczytaj_pytania(sciezka: &str) -> Result<Vec<Pytanie>, Box<dyn Error>> {
    let mut rdr = csv::ReaderBuilder::new()
        .delimiter(b';') // Separator jako bajt (u8)
        .from_path(sciezka)?;

    let mut pytania = Vec::new();
    for (nr, wynik) in rdr.records().enumerate() {
        let p = wynik?;
        let pole = |i| p.get(i).unwrap_or("").to_string();
        let odpowiedzi: [String; 6] = std::array::from_fn(|i| pole(i + 1));

        // W pliku odpowiedzi są numerowane od 1 do 6
        let poprawna = pole(7)
            .trim()
            .parse::<usize>()
            .ok()
            .and_then(|n| n.checked_sub(1))
            .filter(|&i| i < 6 && !odpowiedzi[i].is_empty())
            .ok_or_else(|| format!("Rekord {}: błędny numer poprawnej odpowiedzi", nr + 1))?;

        pytania.push(Pytanie {
            tresc: pole(0),
            odpowiedzi,
            poprawna,
        });
    }

    if pytania.is_empty() {
        return Err("Plik nie zawiera żadnych pytań".into());
    }
    Ok(pytania)
}

impl PogromcaBaz {
    fn new() -> Self {
        let (wybrana_baza, blad) = match wczytaj_pytania(SCIEZKA_TEMP) {
            Ok(wybrana_baza) => (wybrana_baza, None),
            Err(e) => (
                Vec::new(),
                Some(format!("Nie można wczytać {SCIEZKA_TEMP}: {e}")),
            ),
        };
        Self {
            ile: wybrana_baza.len().min(10),
            wybrana_baza,
            blad,
            ekran: Ekran::Start,
            wybrane: Vec::new(),
            numer: 0,
            wybor: None,
            niepoprawne: Vec::new(),
        }
    }

    fn rozpocznij(&mut self) {
        let mut rng = rand::rng();
        self.wybrane = self.wybrana_baza.sample(&mut rng, self.ile).cloned().collect();
        self.wybrane.shuffle(&mut rng); // sample nie gwarantuje losowej kolejności
        self.numer = 0;
        self.wybor = None;
        self.niepoprawne.clear();
        self.ekran = Ekran::Quiz;
    }

    fn ekran_menu(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui|{

            ui.heading("pogromca_baz");
            ui.label("v0.1");
            ui.add_space(12.0);
            ui.button("Polski");
            ui.button("English"); //button that does nothing!
        });

        egui::CollapsingHeader::new("Bazy pytań")
            .default_open(false)
            .show(ui, |ui| {
                for entry in fs::read_dir(SCIEZKA).unwrap() {
                    let entry = entry.unwrap();
                    let path = entry.path();
                    if path.is_file() && path.extension().map(|s| s == "csv").unwrap_or(false) {
                        let mut nazwa =
                            String::from(path.file_name().unwrap().to_str().unwrap_or("plik.csv"));
                        nazwa.truncate(nazwa.len() - 4);
                        ui.link(format!("{}", nazwa));
                    }
                }
            });
    }

    fn ekran_start(&mut self, ui: &mut egui::Ui) {
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.label("Podaj ilość pytań:");
            ui.add(egui::DragValue::new(&mut self.ile).range(1..=self.wybrana_baza.len()));
            ui.label(format!("(w bazie: {})", self.wybrana_baza.len()));
        });
        ui.add_space(12.0);
        if ui.button("Rozpocznij").clicked() {
            self.rozpocznij();
        }
        if ui.button("test").clicked() {
            self.ekran = Ekran::Menu;
        }
    }

    fn ekran_quiz(&mut self, ui: &mut egui::Ui) {
        let pytanie = &self.wybrane[self.numer];

        ui.label(format!(
            "Pytanie {} z {}",
            self.numer + 1,
            self.wybrane.len()
        ));
        ui.add_space(8.0);
        ui.heading(&pytanie.tresc);
        ui.add_space(12.0);

        let mut klikniete = None;
        for (i, odp) in pytanie.odpowiedzi.iter().enumerate() {
            if odp.is_empty() {
                continue;
            }
            let mut przycisk = egui::Button::new(format!("{}. {}", LITERY[i], odp))
                .wrap()
                .min_size(egui::vec2(ui.available_width(), 32.0));

            // Po udzieleniu odpowiedzi podświetl poprawną i błędnie wybraną
            if let Some(wybor) = self.wybor {
                if i == pytanie.poprawna {
                    przycisk = przycisk.fill(egui::Color32::from_rgb(40, 120, 60));
                } else if i == wybor {
                    przycisk = przycisk.fill(egui::Color32::from_rgb(150, 45, 45));
                }
            }

            if ui.add(przycisk).clicked() {
                klikniete = Some(i);
            }
        }

        // Klawisze a-f działają tak jak kliknięcie
        let klawisze = [
            egui::Key::A,
            egui::Key::B,
            egui::Key::C,
            egui::Key::D,
            egui::Key::E,
            egui::Key::F,
        ];
        for (i, klawisz) in klawisze.into_iter().enumerate() {
            if ui.input(|we| we.key_pressed(klawisz)) && !pytanie.odpowiedzi[i].is_empty() {
                klikniete = Some(i);
            }
        }

        ui.add_space(12.0);
        match self.wybor {
            None => {
                if let Some(i) = klikniete {
                    self.wybor = Some(i);
                    if i != pytanie.poprawna {
                        self.niepoprawne.push((pytanie.clone(), i));
                    }
                    ui.ctx().request_repaint();
                }
            }
            Some(wybor) => {
                if wybor == pytanie.poprawna {
                    ui.label("Poprawna odpowiedź!");
                } else {
                    ui.label(format!(
                        "Niepoprawna odpowiedź. Poprawna odpowiedź to: {}",
                        pytanie.odpowiedzi[pytanie.poprawna]
                    ));
                }
                ui.add_space(8.0);

                let ostatnie = self.numer + 1 == self.wybrane.len();
                let napis = if ostatnie { "Zobacz wynik" } else { "Dalej" };
                if ui.button(napis).clicked() {
                    if ostatnie {
                        self.ekran = Ekran::Wynik;
                    } else {
                        self.numer += 1;
                        self.wybor = None;
                    }
                }
            }
        }
    }

    fn ekran_wynik(&mut self, ui: &mut egui::Ui) {
        let ile = self.wybrane.len();
        let dobre = ile - self.niepoprawne.len();

        ui.heading("Koniec");
        ui.add_space(8.0);
        ui.label(format!(
            "Twój wynik wynosi {dobre}/{ile}. Odpowiedział*ś poprawnie na {:.1}% pytań.",
            dobre as f64 / ile as f64 * 100.0
        ));
        ui.add_space(12.0);
        if ui.button("Wróc do menu głównego").clicked() {
            self.ekran = Ekran::Start;
        }

        if !self.niepoprawne.is_empty() {
            ui.add_space(12.0);
            ui.separator();
            ui.heading("Błędne odpowiedzi");
            for (p, wybor) in &self.niepoprawne {
                ui.add_space(8.0);
                ui.strong(&p.tresc);
                ui.label(
                    egui::RichText::new(format!("Twoja odpowiedź: {}", p.odpowiedzi[*wybor]))
                        .color(egui::Color32::from_rgb(150, 45, 45)),
                );
                ui.label(
                    egui::RichText::new(format!(
                        "Poprawna odpowiedź: {}",
                        p.odpowiedzi[p.poprawna]
                    ))
                    .color(egui::Color32::from_rgb(40, 120, 60)),
                );
            }
        }
    }
}

impl eframe::App for PogromcaBaz {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| {
                    if let Some(blad) = &self.blad {
                        ui.colored_label(ui.visuals().error_fg_color, blad);
                        return;
                    }
                    match self.ekran {
                        Ekran::Start => self.ekran_start(ui),
                        Ekran::Menu => self.ekran_menu(ui),
                        Ekran::Quiz => self.ekran_quiz(ui),
                        Ekran::Wynik => self.ekran_wynik(ui),
                    }
                });
        });
    }
}

fn main() -> eframe::Result {
    let opcje = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([600.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        "pogromca_baz",
        opcje,
        Box::new(|cc| {
            cc.egui_ctx.set_zoom_factor(1.25); // większy tekst
            Ok(Box::new(PogromcaBaz::new()))
        }),
    )
}
