use std::time::Duration;

use openstentor_device::arrange::{self, Arrangement, Draft, Hold, Pick};
use openstentor_device::{Session, SimulatedConsole};
use openstentor_protocol::Change;

fn session() -> Session<SimulatedConsole> {
    let mut session = Session::new(SimulatedConsole::realistic());
    session.start().expect("start");
    session.wait_full_sync(Duration::from_secs(1)).expect("full sync");
    session
}

fn send(session: &mut Session<SimulatedConsole>, changes: Vec<Change>) {
    for change in changes {
        let Change::PropertyChanged { path, name, value } = change else { panic!("property write") };
        session.set_property(path, &name, value).expect("write");
    }
}

#[test]
fn a_draft_is_written_step_by_step_and_the_console_never_has_a_source_twice() {
    let mut session = session();
    let tree = session.tree().expect("tree").clone();
    let base = Arrangement::of(&tree);
    let mut draft = Draft::new(base.clone());
    draft.press(Pick::Fader(4));
    draft.press(Pick::Fader(6));
    draft.press(Pick::Fader(5));
    draft.press(Pick::Free);
    draft.drop_on(Hold::Fader(0), Some(1));
    let steps = arrange::plan(&tree, draft.base(), draft.now()).expect("plan");
    assert!(steps.len() >= 5);
    for (done, step) in steps.iter().enumerate() {
        let now = session.tree().expect("tree").clone();
        assert_eq!(
            Arrangement::of(&now),
            base.after(&steps[..done]),
            "the console is where the plan expects it"
        );
        send(&mut session, arrange::writes(&now, &[*step]));
        let after = Arrangement::of(session.tree().expect("tree"));
        assert!(after.check().is_ok(), "a source is on two faders after step {done}: {after:?}");
    }
    assert_eq!(Arrangement::of(session.tree().expect("tree")), *draft.now());
    let console = session.transport_mut().tree.clone().expect("console tree");
    assert_eq!(Arrangement::of(&console), *draft.now(), "the console took every write");
}

#[test]
fn the_steps_that_undo_an_arrangement_bring_the_former_one_back() {
    let mut session = session();
    let tree = session.tree().expect("tree").clone();
    let base = Arrangement::of(&tree);
    let mut wanted = base.clone();
    wanted.swap(0, 3).expect("swap");
    wanted.free(1).expect("free");
    let forward = arrange::plan(&tree, &base, &wanted).expect("plan");
    send(&mut session, arrange::writes(&tree, &forward));
    let middle = session.tree().expect("tree").clone();
    assert_eq!(Arrangement::of(&middle), wanted);
    let back = arrange::plan(&middle, &wanted, &base).expect("plan back");
    send(&mut session, arrange::writes(&middle, &back));
    assert_eq!(Arrangement::of(session.tree().expect("tree")), base);
}

#[test]
fn a_duo_keeps_to_its_own_faders_and_inputs() {
    let mut session = Session::new(SimulatedConsole::duo());
    session.start().expect("start");
    session.wait_full_sync(Duration::from_secs(1)).expect("full sync");
    let tree = session.tree().expect("tree").clone();
    let now = Arrangement::of(&tree);
    assert_eq!(now.physical(), 4);
    let pool = now.pool(&tree, &now);
    assert!(pool.iter().all(|id| *id != 2 && *id != 3), "a Duo has two combo inputs: {pool:?}");
    let fitted = arrange::as_new(&tree, &now).expect("a Duo has a factory assignment");
    assert_eq!(&fitted.arrangement.ids()[..4], [0, 1, 10, 11]);
    let steps = arrange::plan(&tree, &now, &fitted.arrangement).expect("plan");
    for step in &steps {
        assert!(step.fader < now.len());
    }
}
