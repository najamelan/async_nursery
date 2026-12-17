//! Pass a &Nursery to a function.
//! You should see from the output that the slow tasks end after subtask_ref has ended.
//!
//! Expected output in 3 seconds:
//!
//! $ cargo run --example subtask_ref
//!
//! INFO [subtask_ref] nursery created
//! INFO [subtask_ref] spawned slow: 1
//! INFO [subtask_ref] spawned slow: 2
//! INFO [subtask_ref] spawned slow: 3
//! INFO [subtask_ref] spawned slow: 4
//! INFO [subtask_ref] spawned slow: 5
//! INFO [subtask_ref] end of subtask_ref.
//! INFO [subtask_ref] ended slow: 1
//! INFO [subtask_ref] ended slow: 3
//! INFO [subtask_ref] ended slow: 2
//! INFO [subtask_ref] ended slow: 4
//! INFO [subtask_ref] ended slow: 5
//!
mod common;

use
{
	async_executors :: { AsyncStd                 } ,
	async_nursery   :: { Nurse, NurseExt, Nursery } ,
	common          :: { setup_tracing, DynResult } ,
	futures_timer   :: { Delay                    } ,
	std::time       :: { Duration                 } ,
	tracing_crate   :: { info                     } ,
};


fn subtask_ref( amount: usize, nursery: impl Nurse<()> ) -> DynResult<()>
{
	for i in 1..=amount
	{
		nursery.nurse( slow(i) )?;
	}


	info!( "end of subtask_ref." );
	Ok(())
}


// This wants to linger around for an entire minute...zzz
//
async fn slow( i: usize )
{
	info!( "spawned slow: {}", i );
	Delay::new( Duration::from_secs(3) ).await;

	info!( "ended slow: {}", i );
}



#[ async_std::main ]
//
async fn main() -> DynResult<()>
{
	setup_tracing();

	let (nursery, output) = Nursery::new( AsyncStd );

	info!( "nursery created" );

	// subtask_ref will be able to spawn tasks that outlive it's own lifetime,
	// and if its async, we can just spawn it on the nursery as well.
	//
	subtask_ref( 5, &nursery )?;

	// This is necessary. Since we could keep spawning tasks even after starting to poll
	// the output, it can't know that we are done, unless we drop all senders or call
	// `close_nursery`.
	//
	drop( nursery );

	output.await;

	Ok(())
}
