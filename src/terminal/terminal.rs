use std::io::stdout;
use crossterm::{
	execute,
	terminal::{self,
		EnterAlternateScreen,
		LeaveAlternateScreen,
	},
};

pub struct Terminal {}

impl Terminal {
	pub fn new() -> Self {
		Terminal {}
	}

	pub fn init(&self) -> std::io::Result<()> {
		terminal::enable_raw_mode()?;
		execute!(stdout(),
			EnterAlternateScreen,
		)?;
		Ok(())
	}

	pub fn restore(&self) -> std::io::Result<()> {
		terminal::disable_raw_mode()?;
		execute!(stdout(),
			LeaveAlternateScreen
		)?;
		Ok(())
	}
}