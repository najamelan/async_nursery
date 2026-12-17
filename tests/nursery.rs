#![ cfg( feature = "implementation" ) ]
// Tested:
//
// ✔ Verify close_nursery works.
// ✔ Sink: forward spawns the tasks, closing disconnects only that clone.
// ✔ Debug doesn't require the output to be Debug.
// ✔ Verify traits are all available on Nursery.
//
#![ cfg(not( target_arch = "wasm32" )) ]

mod common;

use common::{ import::*, * };


// Verify close_nursery works.
//
#[ async_std::test ]
//
async fn close_nursery() -> DynResult<()>
{
	let (nursery, mut output) = Nursery::new( AsyncStd );
	let nursery2              = nursery.clone();

	nursery2.close_nursery();

	assert!( nursery.nurse(async { 5 + 5 }).is_err() );
	assert!( output.next().await.is_none()           );

	Ok(())
}



// Verify traits are all available on Nursery.
//
#[ async_std::test ]
//
async fn traits() -> DynResult<()>
{
	let (nursery, output) = Nursery::new( AsyncStd );
	let three             = nursery.spawn_blocking( || 3 ).await;

	assert_eq!( three, 3 );

	nursery.yield_now().await;

	nursery.spawn( async {} )?;

	nursery.sleep( std::time::Duration::from_millis(1) ).await;

	drop( nursery );

	output.await;

	Ok(())
}



// Sink: forward spawns every task, then closes the sink. That only disconnects the clone we forwarded
// into, the original can still spawn. The stream ends once the original is dropped too.
//
#[ async_std::test ]
//
async fn sink_close_disconnects_clone() -> DynResult<()>
{
	let     (nursery, output) = Nursery::new( AsyncStd );
	let mut clone             = nursery.clone();
	let     tasks             = futures::stream::iter( vec!
	[
		futures::task::FutureObj::new( Box::new(async { 1 }) ),
		futures::task::FutureObj::new( Box::new(async { 2 }) ),
	]);

	tasks.map(Ok).forward( &mut clone ).await?;

	assert_eq!( clone  .nurse(async { 3 }), Err(NurseErr::Closed) );
	assert_eq!( nursery.nurse(async { 4 }), Ok(())                );

	drop( nursery );

	let mut outputs: Vec<i32> = output.collect().await;

	outputs.sort_unstable();

	assert_eq!( outputs, vec![1, 2, 4] );

	Ok(())
}



// Debug doesn't require the output to be Debug.
//
#[ test ]
//
fn debug()
{
	struct NoDebug;
	let (nursery, output) = Nursery::<_, NoDebug>::new( AsyncStd );

	// The executor's own Debug output isn't ours to test.
	//
	let nursery = format!( "{nursery:?}" );

	assert!( nursery.starts_with("Nursery { spawner: ") );
	assert!( nursery.ends_with(", closed: false }")     );

	assert_eq!( format!("{output:?}"), "NurseryStream { tasks: 0, rx_closed: false }" );
}
