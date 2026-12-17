#![ cfg_attr( nightly, feature(doc_cfg)                       ) ]
#![ doc = include_str!( "../README.md" )                        ]
#![ doc     ( html_root_url = "https://docs.rs/async_nursery" ) ]
#![ forbid  ( unsafe_code                                     ) ]
#![ allow   ( clippy::suspicious_else_formatting              ) ]

#![ warn
(
	anonymous_parameters          ,
	missing_copy_implementations  ,
	missing_debug_implementations ,
	missing_docs                  ,
	nonstandard_style             ,
	rust_2018_idioms              ,
	single_use_lifetimes          ,
	trivial_casts                 ,
	trivial_numeric_casts         ,
	unreachable_pub               ,
	unused_extern_crates          ,
	unused_qualifications         ,
	variant_size_differences      ,
)]

mod error       ;
mod nurse       ;
mod local_nurse ;

pub use
{
	error       :: * ,
	local_nurse :: * ,
	nurse       :: * ,
};


#[ cfg( feature = "tracing"        ) ] mod tracing;
#[ cfg( feature = "implementation" ) ] mod nursery;
#[ cfg( feature = "implementation" ) ] mod nursery_stream;



#[ cfg( feature = "implementation" ) ]
//
pub use
{
	nursery        :: * ,
	nursery_stream :: * ,
};



// External dependencies
//
mod import
{
	pub(crate) use
	{
		futures_channel::mpsc :: { TrySendError                           } ,
		futures_task          :: { FutureObj, LocalFutureObj, SpawnError  } ,
		std                   :: { fmt, future::Future, rc::Rc, sync::Arc } ,
	};



	#[ cfg( feature = "implementation" ) ]
	//
	pub(crate) use
	{
		async_executors       :: { BlockingHandle, JoinHandle, LocalSpawnHandle, SpawnBlocking } ,
		async_executors       :: { SpawnHandle, Timer, TokioIo, YieldNow, YieldNowFut          } ,
		futures               :: { future::{ BoxFuture, FusedFuture }, ready                   } ,
		futures               :: { stream::{ FusedStream, FuturesUnordered }, Sink, Stream     } ,
		futures_channel::mpsc :: { unbounded, UnboundedReceiver, UnboundedSender               } ,
		futures_task          :: { LocalSpawn, Spawn                                           } ,
		std                   :: { pin::Pin, task::{ Context, Poll }, time::Duration           } ,
	};
}
