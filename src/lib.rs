use std::rc::Rc;

use slint::{ModelRc, SharedString, VecModel};

slint::include_modules!();

fn run_app() -> Result<(), slint::PlatformError> {
    let ui = AppWindow::new()?;

    let disciplinas = Rc::new(VecModel::from(vec![
        DisciplinaData {
            codigo: "CG.17".into(),
            nome: "Animação II".into(),
            carga_horaria: "30h".into(),
            sala: "LAB A01".into(),
            professor: "Prof. Rafael Suarez Ziegelmaier".into(),
            presenca_pct: 96,
            faltas: "1 / 7 faltas".into(),
            n1: "8.5".into(),
            n2: "9.0".into(),
            media: "8.8".into(),
            situacao: "Aprovado".into(),
            alerta: false,
        },
        DisciplinaData {
            codigo: "CG.18".into(),
            nome: "Áudio e Vídeo".into(),
            carga_horaria: "60h".into(),
            sala: "LAB A01".into(),
            professor: "Profas. Swanne Souza e Renata Amorim".into(),
            presenca_pct: 88,
            faltas: "4 / 15 faltas".into(),
            n1: "7.4".into(),
            n2: "8.0".into(),
            media: "7.7".into(),
            situacao: "Aprovado".into(),
            alerta: false,
        },
        DisciplinaData {
            codigo: "CG.19".into(),
            nome: "Interatividade Gráfica".into(),
            carga_horaria: "60h".into(),
            sala: "SL A16".into(),
            professor: "Prof. André Ricardo Melo".into(),
            presenca_pct: 78,
            faltas: "10 / 15 faltas (Limite próximo!)".into(),
            n1: "6.5".into(),
            n2: "6.8".into(),
            media: "6.7".into(),
            situacao: "Em Análise".into(),
            alerta: true,
        },
    ]));

    let atividades = Rc::new(VecModel::from(vec![
        AtividadeData {
            disciplina: "Animação II".into(),
            titulo: "Rigging e Keyframes de Personagem".into(),
            peso: "40% da N2".into(),
            descricao: "Configurar esqueleto completo com controles IK/FK no Blender e animar ciclo de caminhada.".into(),
            prazo: "Restam 2 dias".into(),
            status: "pendente".into(),
            nota: "".into(),
        },
        AtividadeData {
            disciplina: "Áudio e Vídeo".into(),
            titulo: "Captação e Edição de Áudio Binaural".into(),
            peso: "30% da N1".into(),
            descricao: "Gravação de foley e paisagem sonora espacializada no Reaper (WAV 48kHz/24-bit).".into(),
            prazo: "Entregue".into(),
            status: "entregue".into(),
            nota: "9.5".into(),
        },
        AtividadeData {
            disciplina: "Interatividade Gráfica".into(),
            titulo: "Protótipo Interativo em WebGL".into(),
            peso: "35% da N2".into(),
            descricao: "Desenvolver cena 3D interativa com Three.js, controle orbital e raycasting.".into(),
            prazo: "Não entregue".into(),
            status: "atrasada".into(),
            nota: "".into(),
        },
    ]));

    ui.set_disciplinas(ModelRc::from(disciplinas));
    ui.set_atividades(ModelRc::from(atividades));

    ui.on_confirmar_presenca_gps(|| {
        println!("Presença confirmada via GPS na rede EDUROAM Campus Olinda!");
    });

    ui.on_abrir_documento(|doc: SharedString| {
        println!("Abrindo documento: {}", doc);
    });

    ui.run()
}

pub fn run_desktop() -> Result<(), slint::PlatformError> {
    run_app()
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app).unwrap();
    run_app().unwrap();
}
