use crate::{ import::* };


/// The error type for errors happening in _async_nursery_.
//
#[ derive( Clone, Copy, PartialEq, Eq, Debug ) ]
#[ non_exhaustive ]
//
pub enum NurseErr
{
	/// The executor failed to spawn the provided task. This means the executor returned an error.
	//
	Spawn,

	/// The nursery is closed and no longer accepts new tasks.
	//
	Closed,
}


impl std::error::Error for NurseErr {}


impl fmt::Display for NurseErr
{
	fn fmt( &self, f: &mut fmt::Formatter<'_> ) -> fmt::Result
	{
		match &self
		{
			NurseErr::Spawn  => write!( f, "The executor failed to spawn the provided task."        ) ,
			NurseErr::Closed => write!( f, "The nursery is closed and no longer accepts new tasks." ) ,
		}
	}
}


impl From<SpawnError> for NurseErr
{
	fn from( _: SpawnError ) -> NurseErr
	{
		NurseErr::Spawn
	}
}


impl<T> From< TrySendError<T> > for NurseErr
{
	fn from( _: TrySendError<T> ) -> NurseErr
	{
		NurseErr::Closed
	}
}


/// Lets you use `?` on a `NurseErr` in a function that returns [`std::thread::Result`], like when the
/// tasks are wrapped in `catch_unwind` (see the `return_catch_unwind` example).
//
impl From<NurseErr> for Box<dyn std::any::Any + Send>
{
	fn from( err: NurseErr ) -> Box<dyn std::any::Any + Send>
	{
		Box::new(err)
	}
}
