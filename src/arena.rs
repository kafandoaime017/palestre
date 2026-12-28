//! Terrain local de démonstration, séparé du serveur et de la VM (annexe E).

use std::fmt;

use crate::{
    execution::*,
    pbc::{Fault, Program},
};

const MAX_CELLS: usize = 65536;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Cell {
    pub wall: bool,
    pub resource: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Agent {
    pub id: u32,
    pub x: u16,
    pub y: u16,
    pub energy: i64,
    pub carried: i64,
    pub alive: bool,
    pub mem: [i64; MEMORY_SIZE],
}

impl Agent {
    pub fn new(id: u32, x: u16, y: u16, energy: i64) -> Self {
        Self {
            id,
            x,
            y,
            energy,
            carried: 0,
            alive: energy > 0,
            mem: [0; MEMORY_SIZE],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArenaError {
    InvalidConfiguration,
    UnknownAgent,
    OutOfBounds,
    BlockedCell,
    ExecutionInterrupted,
    InvalidExecutionResult,
}

impl fmt::Display for ArenaError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Erreur d'arène : {self:?}")
    }
}
impl std::error::Error for ArenaError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct World {
    width: u16,
    height: u16,
    turns_max: u32,
    eat_rate: i64,
    cells: Vec<Cell>,
    agents: [Agent; 2],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnReport {
    pub agent_id: u32,
    pub turn: u32,
    pub gas_used: u16,
    pub fault: Option<Fault>,
    pub act: Option<ActionAttempt>,
    pub trace: Vec<i64>,
}

impl World {
    pub fn new(
        width: u16,
        height: u16,
        mut agents: [Agent; 2],
        turns_max: u32,
        eat_rate: i64,
    ) -> Result<Self, ArenaError> {
        let count = usize::from(width)
            .checked_mul(usize::from(height))
            .ok_or(ArenaError::InvalidConfiguration)?;
        if count == 0 || count > MAX_CELLS || turns_max == 0 || eat_rate < 0 {
            return Err(ArenaError::InvalidConfiguration);
        }
        agents.sort_by_key(|agent| agent.id);
        let [first, second] = &agents;
        if first.id == second.id
            || (first.alive && second.alive && first.x == second.x && first.y == second.y)
            || agents.iter().any(|a| {
                a.x >= width
                    || a.y >= height
                    || a.carried < 0
                    || a.alive != (a.energy > 0)
                    || (!a.alive && a.carried != 0)
            })
        {
            return Err(ArenaError::InvalidConfiguration);
        }
        Ok(Self {
            width,
            height,
            turns_max,
            eat_rate,
            cells: vec![Cell::default(); count],
            agents,
        })
    }

    pub fn agents(&self) -> &[Agent; 2] {
        &self.agents
    }
    pub fn agent(&self, id: u32) -> Option<&Agent> {
        self.agents.iter().find(|agent| agent.id == id)
    }
    fn agent_index(&self, id: u32) -> Result<usize, ArenaError> {
        self.agents
            .iter()
            .position(|agent| agent.id == id)
            .ok_or(ArenaError::UnknownAgent)
    }
    fn index(&self, x: u16, y: u16) -> Result<usize, ArenaError> {
        if x >= self.width || y >= self.height {
            return Err(ArenaError::OutOfBounds);
        }
        Ok(usize::from(y) * usize::from(self.width) + usize::from(x))
    }
    pub fn cell(&self, x: u16, y: u16) -> Option<&Cell> {
        self.index(x, y).ok().and_then(|i| self.cells.get(i))
    }

    pub fn set_resource(&mut self, x: u16, y: u16, amount: i64) -> Result<(), ArenaError> {
        let index = self.index(x, y)?;
        let cell = self.cells.get_mut(index).ok_or(ArenaError::OutOfBounds)?;
        if amount < 0 || (cell.wall && amount > 0) {
            return Err(ArenaError::BlockedCell);
        }
        cell.resource = amount;
        Ok(())
    }

    pub fn set_wall(&mut self, x: u16, y: u16, wall: bool) -> Result<(), ArenaError> {
        let index = self.index(x, y)?;
        if wall && self.agents.iter().any(|a| a.x == x && a.y == y) {
            return Err(ArenaError::BlockedCell);
        }
        let cell = self.cells.get_mut(index).ok_or(ArenaError::OutOfBounds)?;
        if wall && cell.resource > 0 {
            return Err(ArenaError::BlockedCell);
        }
        cell.wall = wall;
        Ok(())
    }

    fn neighbor(&self, x: u16, y: u16, direction: u8) -> Option<(u16, u16)> {
        let (dx, dy) = match direction {
            0 => (0, -1),
            1 => (1, 0),
            2 => (0, 1),
            3 => (-1, 0),
            _ => return None,
        };
        let x = u16::try_from(i32::from(x) + dx).ok()?;
        let y = u16::try_from(i32::from(y) + dy).ok()?;
        (x < self.width && y < self.height).then_some((x, y))
    }

    fn sense(&self, index: usize, turn: u32, k: u8) -> Result<i64, Fault> {
        let a = self.agents.get(index).ok_or(Fault::BadSensor)?;
        match k {
            0 => Ok(i64::from(a.x)),
            1 => Ok(i64::from(a.y)),
            2 => Ok(a.energy),
            3 => Ok(a.carried),
            4 => self
                .cell(a.x, a.y)
                .map(|c| c.resource)
                .ok_or(Fault::BadSensor),
            5 => Ok(i64::from(turn)),
            6 => Ok(i64::from(a.id)),
            7 => Ok(self
                .agents
                .iter()
                .find(|other| other.id != a.id && other.alive)
                .map_or(-1, |other| {
                    i64::from(a.x.abs_diff(other.x)) + i64::from(a.y.abs_diff(other.y))
                })),
            8 | 9 | 13 => {
                let mut mask = 0;
                for direction in 0..4 {
                    let neighbor = self.neighbor(a.x, a.y, direction);
                    let present = match k {
                        8 => neighbor
                            .and_then(|(x, y)| self.cell(x, y))
                            .is_none_or(|cell| cell.wall),
                        9 => neighbor
                            .and_then(|(x, y)| self.cell(x, y))
                            .is_some_and(|cell| !cell.wall && cell.resource > 0),
                        _ => neighbor.is_some_and(|(x, y)| {
                            self.agents
                                .iter()
                                .any(|other| other.alive && other.x == x && other.y == y)
                        }),
                    };
                    if present {
                        mask |= 1_i64 << direction;
                    }
                }
                Ok(mask)
            }
            10 => Ok(i64::from(self.width) - 1),
            11 => Ok(i64::from(self.height) - 1),
            12 => Ok(i64::from(self.turns_max)),
            _ => Err(Fault::BadSensor),
        }
    }

    fn action(&mut self, index: usize, kind: ActionKind, arg: i64) -> Result<bool, ArenaError> {
        let actor = self
            .agents
            .get(index)
            .ok_or(ArenaError::UnknownAgent)?
            .clone();
        if kind == ActionKind::Move {
            let Some((x, y)) = u8::try_from(arg)
                .ok()
                .and_then(|dir| self.neighbor(actor.x, actor.y, dir))
            else {
                return Ok(false);
            };
            if self.cell(x, y).is_none_or(|cell| cell.wall)
                || self.agents.iter().any(|a| a.alive && a.x == x && a.y == y)
            {
                return Ok(false);
            }
            let a = self.agents.get_mut(index).ok_or(ArenaError::UnknownAgent)?;
            a.x = x;
            a.y = y;
            a.energy = a.energy.wrapping_sub(1);
            return Ok(true);
        }
        if arg < 0 && matches!(kind, ActionKind::Drop | ActionKind::Eat) {
            return Ok(false);
        }
        let cell_index = self.index(actor.x, actor.y)?;
        let cell = self
            .cells
            .get_mut(cell_index)
            .ok_or(ArenaError::OutOfBounds)?;
        let a = self.agents.get_mut(index).ok_or(ArenaError::UnknownAgent)?;
        match kind {
            ActionKind::Take => {
                let amount = cell.resource.min(5);
                cell.resource = cell.resource.wrapping_sub(amount);
                a.carried = a.carried.wrapping_add(amount);
            }
            ActionKind::Drop => {
                let amount = arg.min(a.carried);
                a.carried = a.carried.wrapping_sub(amount);
                cell.resource = cell.resource.wrapping_add(amount);
            }
            ActionKind::Eat => {
                let amount = arg.min(a.carried);
                a.carried = a.carried.wrapping_sub(amount);
                a.energy = a.energy.wrapping_add(self.eat_rate.wrapping_mul(amount));
            }
            ActionKind::Move => {}
        }
        Ok(true)
    }

    pub fn environment<'a>(
        &'a mut self,
        id: u32,
        turn: u32,
        draws: &'a mut dyn Iterator<Item = i64>,
    ) -> Result<ArenaEnvironment<'a>, ArenaError> {
        let index = self.agent_index(id)?;
        if turn == 0 || turn > self.turns_max || !self.agents.get(index).is_some_and(|a| a.alive) {
            return Err(ArenaError::InvalidConfiguration);
        }
        Ok(ArenaEnvironment {
            world: self,
            index,
            turn,
            draws,
            acted: false,
        })
    }

    /// Un tour seulement : Joel organisera les tours complets en ordre croissant d'ID.
    pub fn run_turn(
        &mut self,
        id: u32,
        turn: u32,
        program: &Program,
        budget: u16,
        executor: &mut dyn Executor,
        draws: &mut dyn Iterator<Item = i64>,
    ) -> Result<TurnReport, ArenaError> {
        if budget == 0 {
            return Err(ArenaError::InvalidConfiguration);
        }
        let index = self.agent_index(id)?;
        let mem = self.agents.get(index).ok_or(ArenaError::UnknownAgent)?.mem;
        let snapshot = self.clone();
        let result = executor.execute(
            program,
            mem,
            budget,
            &mut self.environment(id, turn, draws)?,
        );
        let result = match result {
            Ok(result) => result,
            Err(_) => {
                *self = snapshot;
                return Err(ArenaError::ExecutionInterrupted);
            }
        };
        if result.gas_used > budget
            || result.trace.len() > usize::from(budget)
            || result.fault == Some(Fault::BadHeader)
        {
            *self = snapshot;
            return Err(ArenaError::InvalidExecutionResult);
        }
        if result.fault.is_some() {
            *self = snapshot;
        } else {
            self.agents
                .get_mut(index)
                .ok_or(ArenaError::UnknownAgent)?
                .mem = result.mem;
        }
        self.finish_turn(index)?;
        Ok(TurnReport {
            agent_id: id,
            turn,
            gas_used: result.gas_used,
            fault: result.fault,
            act: result.act,
            trace: result.trace,
        })
    }

    fn finish_turn(&mut self, index: usize) -> Result<(), ArenaError> {
        let a = self.agents.get_mut(index).ok_or(ArenaError::UnknownAgent)?;
        a.energy = a.energy.wrapping_sub(1);
        if a.energy <= 0 {
            a.alive = false;
            let (x, y, amount) = (a.x, a.y, a.carried);
            a.carried = 0;
            let index = self.index(x, y)?;
            let cell = self.cells.get_mut(index).ok_or(ArenaError::OutOfBounds)?;
            cell.resource = cell.resource.wrapping_add(amount);
        }
        Ok(())
    }

    /// À appeler après tous les agents d'un tour, jamais entre deux agents.
    pub fn finished(&self, turn: u32) -> bool {
        turn >= self.turns_max || self.agents.iter().filter(|a| a.alive).count() <= 1
    }

    pub fn winner(&self) -> Option<u32> {
        let [a, b] = &self.agents;
        match (a.carried, a.energy).cmp(&(b.carried, b.energy)) {
            std::cmp::Ordering::Greater => Some(a.id),
            std::cmp::Ordering::Less => Some(b.id),
            std::cmp::Ordering::Equal => None,
        }
    }
}

pub struct ArenaEnvironment<'a> {
    world: &'a mut World,
    index: usize,
    turn: u32,
    draws: &'a mut dyn Iterator<Item = i64>,
    acted: bool,
}

impl Environment for ArenaEnvironment<'_> {
    fn sense(&mut self, k: u8) -> Result<i64, EnvironmentError> {
        self.world
            .sense(self.index, self.turn, k)
            .map_err(EnvironmentError::Fault)
    }
    fn act(&mut self, kind: ActionKind, arg: i64) -> Result<bool, EnvironmentError> {
        if self.acted {
            return Err(EnvironmentError::Fault(Fault::AlreadyActed));
        }
        self.acted = true;
        self.world
            .action(self.index, kind, arg)
            .map_err(|_| EnvironmentError::Fault(Fault::BadAction))
    }
    fn rand(&mut self) -> Result<i64, EnvironmentError> {
        self.draws.next().ok_or(EnvironmentError::Disconnected)
    }
}
