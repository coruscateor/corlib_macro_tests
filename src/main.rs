use std::rc::{Rc, Weak};

use corlib::any::{AsAnyRef, AsAnyMut};

use corlib_macros::{AsAnyMut, AsAnyRef, WeakSelf}; //ArcDefault, RcDefault,

//use corlib::rc::{RcDefault, ArcDefault};

use corlib::WeakSelf;

//use std::{any::Any, marker::PhantomData};

#[derive(AsAnyRef)]
struct RefTestStruct;

impl RefTestStruct
{

    pub fn new() -> Self
    {

        Self { }

    }
    
}

#[derive(AsAnyRef)]
#[allow(unused)]
struct RefTestGenericStruct<T: 'static>
{

    //phantom: PhantomData<T>
    test: T

}

impl<T> RefTestGenericStruct<T>
{

    pub fn new(test: T) -> Self
    {

        Self { test }

    }

    //impl_get_ref!(test, T);
    
}

#[derive(AsAnyMut)]
struct MutTestStruct;

impl MutTestStruct
{

    pub fn new() -> Self
    {

        Self { }

    }
    
}

#[derive(AsAnyMut)]
#[allow(unused)]
struct MutTestGenericStruct<T: 'static>
{

    test: T

}

impl<T> MutTestGenericStruct<T>
{

    pub fn new(test: T) -> Self
    {

        Self { test }

    }
    
}

//

/*
#[derive(Default, RcDefault)]
struct RcTestStruct;

#[derive(Default, ArcDefault)]
struct ArcTestStruct;
*/

#[derive(WeakSelf)]
struct WeakTestStruct
{

    weak_self: Weak<Self>

}

impl WeakTestStruct
{

    pub fn new() -> Rc<Self>
    {

        Rc::new_cyclic(|weak_self|
        {

            Self
            {

                weak_self: weak_self.clone()

            }

        })

    }

}


/*
impl RcTestStruct
{

    pub fn new() -> Self
    {

        Self { }

    }
    
}
*/

fn main()
{

    //Ref

    let ref_test = RefTestStruct::new();

    let aar = ref_test.as_any_ref();

    let dc_ref_test = aar.downcast_ref::<RefTestStruct>();

    let _res = dc_ref_test.unwrap();

    //

    let ref_test = RefTestGenericStruct::<u32>::new(1);

    let aar = ref_test.as_any_ref();

    let dc_ref_test = aar.downcast_ref::<RefTestGenericStruct::<u32>>();

    let _res = dc_ref_test.unwrap();

    // Mut

    let mut mut_test = MutTestStruct::new();

    //{

    let aam = mut_test.as_any_mut();

    let dc_mut_test = aam.downcast_ref::<MutTestStruct>();

    let _res = dc_mut_test.unwrap();

    //}

    let aam = mut_test.as_any_ref();

    let dc_mut_test = aam.downcast_ref::<MutTestStruct>();

    let _res = dc_mut_test.unwrap();

    // Mut

    let mut mut_test = MutTestGenericStruct::<u32>::new(2);

    //{

    let aam = mut_test.as_any_mut();

    let dc_mut_test = aam.downcast_ref::<MutTestGenericStruct::<u32>>();

    let _res = dc_mut_test.unwrap();

    //}

    let aam = mut_test.as_any_ref();

    let dc_mut_test = aam.downcast_ref::<MutTestGenericStruct::<u32>>();

    let _res = dc_mut_test.unwrap();

    //

    //RcDefault

    //let def = RcTestStruct::default();

    /*
    let _rc_default = RcTestStruct::rc_default();

    //ArcDefault

    let _arc_default = ArcTestStruct::arc_default();
    */

    //WeakSelf

    let wts = WeakTestStruct::new();

    let _ws = wts.weak_self();

    let ws_ref = wts.weak_self_ref();

    let _ = ws_ref.clone();
    
    println!("\nIt works!\n");

}
