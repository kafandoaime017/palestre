//! Règles du monde testées sans prétendre exécuter des instructions PBC.
use palestre::{
    arena::*,
    execution::*,
    pbc::{Fault, Program},
};

fn world() -> World {
    let mut world = World::new(
        3,
        3,
        [Agent::new(2, 1, 0, 100), Agent::new(1, 0, 0, 100)],
        500,
        10,
    )
    .unwrap();
    world.set_resource(0, 0, 8).unwrap();
    world.set_resource(0, 1, 3).unwrap();
    world
}
fn program() -> Program {
    Program::from_bytes(b"PBC1\x01\x00\x00\x00\x00\x00\x00\x01\x00").unwrap()
}

#[test]
fn sensors_follow_specification_including_masks_and_maximum_indices() {
    let mut world = world();
    let mut draws = std::iter::empty();
    let mut env = world.environment(1, 7, &mut draws).unwrap();
    let expected = [0, 0, 100, 0, 8, 7, 1, 1, 9, 4, 2, 2, 500, 2];
    for (k, value) in expected.into_iter().enumerate() {
        assert_eq!(env.sense(k as u8), Ok(value), "capteur {k}");
    }
    for k in 14..=255 {
        assert_eq!(env.sense(k), Err(EnvironmentError::Fault(Fault::BadSensor)));
    }
}

#[test]
fn dead_agents_do_not_count_in_distance_or_occupancy() {
    let mut world = World::new(
        3,
        3,
        [Agent::new(1, 0, 0, 100), Agent::new(2, 1, 0, 0)],
        500,
        10,
    )
    .unwrap();
    let mut draws = std::iter::empty();
    let mut env = world.environment(1, 1, &mut draws).unwrap();
    assert_eq!(env.sense(7), Ok(-1));
    assert_eq!(env.sense(13), Ok(0));
    assert_eq!(env.act(ActionKind::Move, 1), Ok(true));
}

#[test]
fn take_eat_and_drop_apply_limits_and_configured_rate() {
    let mut world = world();
    let mut draws = std::iter::empty();
    assert_eq!(
        world
            .environment(1, 1, &mut draws)
            .unwrap()
            .act(ActionKind::Take, -99),
        Ok(true)
    );
    assert_eq!(world.agent(1).unwrap().carried, 5);
    assert_eq!(world.cell(0, 0).unwrap().resource, 3);
    assert_eq!(
        world
            .environment(1, 2, &mut draws)
            .unwrap()
            .act(ActionKind::Eat, 2),
        Ok(true)
    );
    assert_eq!(world.agent(1).unwrap().energy, 120);
    assert_eq!(world.agent(1).unwrap().carried, 3);
    assert_eq!(
        world
            .environment(1, 3, &mut draws)
            .unwrap()
            .act(ActionKind::Drop, 99),
        Ok(true)
    );
    assert_eq!(world.agent(1).unwrap().carried, 0);
    assert_eq!(world.cell(0, 0).unwrap().resource, 6);
    for kind in [ActionKind::Eat, ActionKind::Drop] {
        assert_eq!(
            world.environment(1, 4, &mut draws).unwrap().act(kind, -1),
            Ok(false)
        );
    }
}

#[test]
fn failed_action_consumes_the_only_action_and_movement_checks_blockers() {
    let mut world = world();
    let mut draws = std::iter::empty();
    let mut env = world.environment(1, 1, &mut draws).unwrap();
    assert_eq!(env.act(ActionKind::Move, 1), Ok(false)); // Agent vivant à l'est.
    assert_eq!(
        env.act(ActionKind::Take, 0),
        Err(EnvironmentError::Fault(Fault::AlreadyActed))
    );
    for dir in [-1, 0, 3, 4, 256] {
        assert_eq!(
            world
                .environment(1, 2, &mut draws)
                .unwrap()
                .act(ActionKind::Move, dir),
            Ok(false)
        );
    }
    world.set_wall(0, 1, true).unwrap_err(); // Une ressource est déjà présente.
    world.set_resource(0, 1, 0).unwrap();
    world.set_wall(0, 1, true).unwrap();
    assert_eq!(
        world
            .environment(1, 3, &mut draws)
            .unwrap()
            .act(ActionKind::Move, 2),
        Ok(false)
    );
    world.set_wall(0, 1, false).unwrap();
    assert_eq!(
        world
            .environment(1, 4, &mut draws)
            .unwrap()
            .act(ActionKind::Move, 2),
        Ok(true)
    );
    let a = world.agent(1).unwrap();
    assert_eq!((a.x, a.y, a.energy), (0, 1, 99));
}

enum Mode {
    Success,
    Fault,
    Idle,
    Interrupted,
    InvalidResult,
}
struct TestExecutor(Mode);
impl Executor for TestExecutor {
    fn execute(
        &mut self,
        _: &Program,
        mut mem: [i64; 256],
        _: u16,
        env: &mut dyn Environment,
    ) -> Result<ExecutionResult, EnvironmentError> {
        let mut result = ExecutionResult {
            mem,
            gas_used: 0,
            fault: None,
            act: None,
            trace: vec![],
        };
        match self.0 {
            Mode::Success => {
                let ok = env.act(ActionKind::Take, 0)?;
                mem[0] = 42;
                result.mem = mem;
                result.act = Some(ActionAttempt {
                    kind: ActionKind::Take,
                    arg: 0,
                    ok,
                });
            }
            Mode::Fault | Mode::InvalidResult => {
                let ok = env.act(ActionKind::Move, 2)?;
                mem[0] = 99;
                result.mem = mem;
                result.act = Some(ActionAttempt {
                    kind: ActionKind::Move,
                    arg: 2,
                    ok,
                });
                result.fault = Some(Fault::DivByZero);
                result.gas_used = 12;
                result.trace = vec![7];
                if matches!(self.0, Mode::InvalidResult) {
                    result.gas_used = 1001;
                }
            }
            Mode::Idle => {}
            Mode::Interrupted => {
                env.rand()?;
            }
        }
        Ok(result)
    }
}

#[test]
fn fault_rolls_back_world_and_memory_but_preserves_report_and_turn_energy_cost() {
    let mut world = world();
    let mut draws = std::iter::empty();
    let report = world
        .run_turn(
            1,
            1,
            &program(),
            1000,
            &mut TestExecutor(Mode::Fault),
            &mut draws,
        )
        .unwrap();
    let a = world.agent(1).unwrap();
    assert_eq!((a.x, a.y, a.energy, a.mem[0]), (0, 0, 99, 0));
    assert_eq!(report.fault, Some(Fault::DivByZero));
    assert_eq!(report.gas_used, 12);
    assert_eq!(report.trace, [7]);
    assert_eq!(
        report.act,
        Some(ActionAttempt {
            kind: ActionKind::Move,
            arg: 2,
            ok: true
        })
    );
}

#[test]
fn successful_turn_commits_memory_and_resources() {
    let mut world = world();
    let mut draws = std::iter::empty();
    world
        .run_turn(
            1,
            1,
            &program(),
            1000,
            &mut TestExecutor(Mode::Success),
            &mut draws,
        )
        .unwrap();
    let a = world.agent(1).unwrap();
    assert_eq!((a.mem[0], a.carried, a.energy), (42, 5, 99));
    assert_eq!(world.cell(0, 0).unwrap().resource, 3);
}

#[test]
fn death_deposits_carried_resources_and_end_check_is_explicit() {
    let mut a = Agent::new(1, 0, 0, 1);
    a.carried = 4;
    let mut world = World::new(2, 1, [a, Agent::new(2, 1, 0, 10)], 500, 10).unwrap();
    world.set_resource(0, 0, 2).unwrap();
    let mut draws = std::iter::empty();
    world
        .run_turn(
            1,
            1,
            &program(),
            1000,
            &mut TestExecutor(Mode::Idle),
            &mut draws,
        )
        .unwrap();
    let a = world.agent(1).unwrap();
    assert!(!a.alive);
    assert_eq!(a.carried, 0);
    assert_eq!(world.cell(0, 0).unwrap().resource, 6);
    assert!(world.finished(1));
}

#[test]
fn interruption_and_invalid_engine_result_restore_snapshot_without_fabricated_report() {
    let mut world = world();
    let before = world.clone();
    let mut draws = std::iter::empty();
    assert_eq!(
        world.run_turn(
            1,
            1,
            &program(),
            1000,
            &mut TestExecutor(Mode::Interrupted),
            &mut draws
        ),
        Err(ArenaError::ExecutionInterrupted)
    );
    assert_eq!(world, before);
    assert_eq!(
        world.run_turn(
            1,
            1,
            &program(),
            1000,
            &mut TestExecutor(Mode::InvalidResult),
            &mut draws
        ),
        Err(ArenaError::InvalidExecutionResult)
    );
    assert_eq!(world, before);
}

#[test]
fn supplied_random_values_are_used_in_order_and_exhaustion_is_an_error() {
    let mut world = world();
    let mut draws = [-7, 42].into_iter();
    let mut env = world.environment(1, 1, &mut draws).unwrap();
    assert_eq!(env.rand(), Ok(-7));
    assert_eq!(env.rand(), Ok(42));
    assert_eq!(env.rand(), Err(EnvironmentError::Disconnected));
}

#[test]
fn configuration_is_bounded_and_identifiers_never_break_a_tie() {
    let agents = [Agent::new(20, 1, 0, 100), Agent::new(10, 0, 0, 100)];
    let world = World::new(2, 1, agents.clone(), 500, 10).unwrap();
    assert_eq!(
        world.agents().iter().map(|a| a.id).collect::<Vec<_>>(),
        [10, 20]
    );
    assert_eq!(world.winner(), None);
    assert!(!world.finished(499));
    assert!(world.finished(500));
    assert!(World::new(0, 1, agents.clone(), 500, 10).is_err());
    assert!(World::new(u16::MAX, u16::MAX, agents.clone(), 500, 10).is_err());
    assert!(World::new(2, 1, agents, 0, 10).is_err());
}
