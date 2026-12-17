#![ allow( unused_imports, dead_code ) ]

pub type DynError         = Box<dyn std::error::Error + 'static>;
pub type DynResult<T>     = Result<T, DynError>;
pub type DynSendError     = Box<dyn std::error::Error + Send + Sync + 'static>;
pub type DynSendResult<T> = Result<T, DynSendError>;


pub mod import
{
	pub use
	{
		async_executors :: { *                                                                                    } ,
		async_nursery   :: { *                                                                                    } ,
		futures         :: { channel::mpsc, executor::block_on, task::SpawnExt, SinkExt, StreamExt, TryStreamExt  } ,
		futures_timer   :: { Delay                                                                                } ,
		std             :: { convert::TryFrom, rc::Rc                                                             } ,
		std             :: { sync::{ atomic::{ AtomicBool, AtomicUsize, Ordering::SeqCst }, Arc }, time::Duration } ,
	};


	#[ cfg(not( target_arch = "wasm32" )) ]
	//
	use tokio::{ runtime::Builder };
}
