#![ cfg( feature = "implementation" ) ]
// Tested:
//
// ✔ return values
// ✔ return values - single thread.
// ✔ early return on error.
// ✔ return catch_unwind: the other tasks still return their value.
// ✔ a panic in a task resumes with its original payload when awaiting the NurseryStream.
//
#![ cfg(not( target_arch = "wasm32" )) ]

mod common;

use
{
	common  :: { import::*, *                      } ,
	futures :: { FutureExt                         } ,
	std     :: { any::Any, panic::AssertUnwindSafe } ,
};



// Basic usage within function.
//
#[ async_std::test ]
//
async fn in_method() -> DynSendResult<()>
{
	let (nursery, output) = Nursery::new( AsyncStd );

	nursery.nurse( async { 5 + 5 } )?;
	nursery.nurse( async { 5 + 5 } )?;

	drop( nursery );


	let sum = output.fold( 0, |acc, x| async move
	{
		acc + x

	}).await;


	assert_eq!( 20, sum );

	Ok(())
}



// Basic usage within function.
//
#[ test ]
//
fn in_method_local() -> DynResult<()>
{
	let exec              = TokioCt::new()?;
	let (nursery, output) = Nursery::new( exec.clone() );

	nursery.nurse( async { 5 + 5 } )?;
	nursery.nurse( async { 5 + 5 } )?;

	drop( nursery );

	let sum = exec.block_on( output.fold(0, |acc, x| async move
	{
		acc + x
	}));

	assert_eq!( 20, sum );

	Ok(())
}



async fn return_error() -> DynSendResult<()>
{
	let (nursery, mut output) = Nursery::new( AsyncStd );

	nursery.nurse( slow()  )?;
	nursery.nurse( wrong() )?;

	drop( nursery );


	while output.try_next().await?.is_some() {}


	unreachable!( "drop Nursery and NurseryStream" );
}



async fn slow() -> DynSendResult<()>
{
	Delay::new( Duration::from_secs(5) ).await;

	unreachable!( "Should never get executed because of error in wrong." );
}


async fn wrong() -> DynSendResult<()>
{
	Err( "I don't like waiting.".into() )
}


// early return on error.
//
#[ async_std::test ]
//
async fn early_return_error() -> DynSendResult<()>
{
	let err = return_error().await;

	assert!( err.is_err() );

	Ok(())
}


// A panic with a payload that isn't a string, to verify it's passed on as is.
//
#[ derive( Debug, PartialEq ) ]
//
struct Payload( u8 );


// Awaiting the output resumes the panic of the task.
//
async fn task_panic( exec: impl SpawnHandle<()> )
{
	let (nursery, output) = Nursery::new( exec );


	nursery.nurse( async
	{
		std::panic::panic_any( Payload(3) )

	}).expect( "nurse" );


	drop( nursery );

	// StreamExt has a catch_unwind too, and NurseryStream is both a Future and a Stream.
	//
	let err = FutureExt::catch_unwind( AssertUnwindSafe(output) ).await.expect_err( "the panic should propagate" );

	assert_eq!( Some(&Payload(3)), err.downcast_ref() );
}



#[ async_std::test ]
//
async fn task_panic_async_std()
{
	task_panic( AsyncStd ).await;
}


#[ test ]
//
fn task_panic_tokio_ct()
{
	let exec = TokioCt::new().expect( "create executor" );

	exec.block_on( task_panic(exec.clone()) );
}


#[ test ]
//
fn task_panic_tokio_tp()
{
	let exec = TokioTp::new().expect( "create executor" );

	exec.block_on( task_panic(exec.clone()) );
}


// With catch_unwind in the tasks, a panic is just an output, and the other tasks still return theirs.
//
#[ async_std::test ]
//
async fn return_catch_unwind()
{
	let (nursery, output) = Nursery::new( AsyncStd );

	nursery.nurse( async { panic!( "task panics" ) }.catch_unwind() ).expect( "nurse" );
	nursery.nurse( async { 5                       }.catch_unwind() ).expect( "nurse" );
	drop( nursery );

	let results: Vec< Result<i32, Box<dyn Any + Send>> > = output.collect().await;

	assert_eq!( 2, results.len() );
	assert_eq!( 1, results.iter().filter(|r| r.is_err()).count() );
	assert_eq!( vec![5], results.into_iter().flatten().collect::<Vec<_>>() );
}
