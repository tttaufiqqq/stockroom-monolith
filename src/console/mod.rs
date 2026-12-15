mod inspire;
mod set_password;

use laravel::schedule::{self, Schedule};

use crate::actions::reorder;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.call(reorder::refresh).daily();
}
