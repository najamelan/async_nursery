#![ cfg(all( feature = "tracing", feature = "implementation" )) ]
// Tested:
//
// ✔ Verify close_nursery works.
// ✔ test forwarding of traits on tracing types.
// ✔ Nurse on Instrumented and WithDispatch: the task runs in the span, with the subscriber.
// ✔ LocalNurse on Instrumented and WithDispatch: the same for local tasks.
//
#![ cfg(all( not(target_arch = "wasm32"), feature = "tracing" )) ]

mod common;

use common          :: { import::*, *                          } ;
use tracing_futures :: { Instrument, WithSubscriber            } ;
use tracing_crate   :: { dispatcher, info_span, Dispatch, Span } ;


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



// Verify traits are all available on Instrumented.
//
#[ async_std::test ]
//
async fn traits() -> DynResult<()>
{
	let (nursery, output) = Nursery::new( AsyncStd );
	let nursery           = nursery.instrument( info_span!("instrumented") );
	let three             = nursery.spawn_blocking( || 3 ).await;

	assert_eq!( three, 3 );

	nursery.yield_now().await;

	nursery.spawn( async {} )?;

	nursery.sleep( std::time::Duration::from_millis(1) ).await;

	drop( nursery );

	output.await;

	Ok(())
}



// The name of the span the task runs in, as seen by the subscriber that is the default while it runs.
// Without a subscriber spans are disabled, so this is None unless both WithDispatch and Instrumented
// did their job.
//
async fn current_span() -> Option<&'static str>
{
	Span::current().metadata().map( |m| m.name() )
}


// A subscriber and a span created for it.
//
fn dispatch_and_span() -> (Dispatch, Span)
{
	let dispatch = Dispatch::new( tracing_subscriber::registry() );
	let span     = dispatcher::with_default( &dispatch, || info_span!( "nursed" ) );

	(dispatch, span)
}



// Nurse on Instrumented and WithDispatch.
//
#[ async_std::test ]
//
async fn nurse_instrumented() -> DynResult<()>
{
	let (dispatch, span      ) = dispatch_and_span();
	let (nursery , mut output) = Nursery::new( AsyncStd );
	let nursery                = nursery.with_subscriber( dispatch ).instrument( span );

	nursery.nurse( current_span() )?;

	drop( nursery );

	assert_eq!( output.next().await, Some(Some("nursed")) );
	assert_eq!( output.next().await, None                 );

	Ok(())
}



// LocalNurse on Instrumented and WithDispatch.
//
#[ test ]
//
fn nurse_local_instrumented() -> DynResult<()>
{
	let (dispatch, span)      = dispatch_and_span();
	let exec                  = TokioCt::new()?;
	let (nursery, mut output) = Nursery::new( exec.clone() );
	let nursery               = nursery.with_subscriber( dispatch ).instrument( span );

	exec.block_on( async
	{
		nursery.nurse_local( current_span() )?;

		drop( nursery );

		assert_eq!( output.next().await, Some(Some("nursed")) );
		assert_eq!( output.next().await, None                 );

		Ok(())
	})
}
