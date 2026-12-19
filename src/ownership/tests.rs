use super::*;
fn fixture()->Book {Book::new(vec![(1,500),(2,700),(3,0),(10,300)],vec![(101,1),(102,2),(103,3)],vec![(9,Company{account:10,issued:100,owners:BTreeMap::from([(1,100)])})]).unwrap()}
fn offer(units:u64,price:i64)->Command {Command::Offer{firm:9,buyer:2,units,price,expires:2}}
fn reject(b:&mut Book,actor:Id,seq:u64,c:Command,e:Error) {let before=b.snapshot();assert_eq!(b.execute(actor,seq,c),Err(e));assert_eq!(b.snapshot(),before);}
fn reconcile(before:&Book,after:&Book,r:&Receipt) {
    assert_eq!(r.entries.iter().map(|e|i128::from(e.delta)).sum::<i128>(),0);
    for (&id,&opening) in &before.cash {let delta:i128=r.entries.iter().filter(|e|e.account==id).map(|e|i128::from(e.delta)).sum();assert_eq!(i128::from(after.cash[&id]),i128::from(opening)+delta);}
    after.validate().unwrap();
}
#[test] fn secondary_sale_pays_seller_and_replay_is_atomic() {
    let mut b=fixture();let r=b.execute(101,1,offer(25,200)).unwrap();assert_eq!(r.offer,Some(1));assert_eq!(b.reserved(9,1),25);
    let before=b.clone();let r=b.execute(102,2,Command::Accept{offer:1}).unwrap();reconcile(&before,&b,&r);
    assert_eq!(b.cash(1),Some(700));assert_eq!(b.cash(2),Some(500));assert_eq!(b.cash(10),Some(300));assert_eq!(b.company(9).unwrap().owners,BTreeMap::from([(1,75),(2,25)]));
    reject(&mut b,102,2,Command::Accept{offer:1},Error::Sequence);
    reject(&mut b,102,3,Command::Accept{offer:1},Error::Missing);
}
#[test] fn contribution_and_draw_are_not_sales() {
    let mut b=fixture();let before=b.clone();let r=b.execute(101,1,Command::Contribute{firm:9,amount:100}).unwrap();reconcile(&before,&b,&r);
    assert_eq!(b.cash(1),Some(400));assert_eq!(b.cash(10),Some(400));assert_eq!(r.entries[0].reason,Reason::CapitalContribution);
    let before=b.clone();let r=b.execute(101,2,Command::Distribute{firm:9,amount:150}).unwrap();reconcile(&before,&b,&r);assert_eq!(b.cash(1),Some(550));assert_eq!(b.cash(10),Some(250));
    b.execute(101,3,offer(25,200)).unwrap();b.execute(102,4,Command::Accept{offer:3}).unwrap();
    reject(&mut b,101,5,Command::Contribute{firm:9,amount:1},Error::Unauthorized);
    reject(&mut b,101,5,Command::Distribute{firm:9,amount:1},Error::Unauthorized);
}
#[test] fn largest_remainder_and_ties_are_deterministic() {
    for (holdings,amount,expected) in [(vec![(1,2),(2,1)],5,(503,702)),(vec![(2,1),(1,1)],1,(501,700))] {
        let mut b=fixture();let f=b.firms.get_mut(&9).unwrap();f.issued=holdings.iter().map(|x|x.1).sum();f.owners=holdings.into_iter().collect();
        let before=b.clone();let r=b.scenario_distribution(1,9,amount).unwrap();reconcile(&before,&b,&r);
        assert_eq!((b.cash[&1],b.cash[&2]),expected);
    }
}
#[test] fn reservations_cancellation_and_expiry() {
    let mut b=fixture();b.execute(101,1,offer(80,200)).unwrap();
    reject(&mut b,101,2,offer(21,10),Error::Shares);
    reject(&mut b,102,2,Command::Cancel{offer:1},Error::Unauthorized);
    b.execute(101,2,Command::Cancel{offer:1}).unwrap();assert_eq!(b.reserved(9,1),0);
    b.execute(101,3,offer(100,200)).unwrap();b.advance_day(4,2).unwrap();assert_eq!(b.reserved(9,1),100);
    b.advance_day(5,3).unwrap();assert_eq!(b.reserved(9,1),0);
    reject(&mut b,102,6,Command::Accept{offer:3},Error::Missing);
    let old=b.snapshot();assert_eq!(b.advance_day(6,2),Err(Error::Invalid));assert_eq!(b.snapshot(),old);
}
#[test] fn rejection_preserves_offers_and_sequence() {
    let mut b=fixture();
    reject(&mut b,999,1,offer(1,1),Error::Unauthorized);
    reject(&mut b,101,2,offer(1,1),Error::Sequence);
    for (units,price) in [(0,1),(1,0),(1,-1)] {reject(&mut b,101,1,offer(units,price),Error::Invalid);}
    reject(&mut b,101,1,Command::Offer{firm:99,buyer:2,units:1,price:1,expires:1},Error::Missing);
    for buyer in [1,10,999] {reject(&mut b,101,1,Command::Offer{firm:9,buyer,units:1,price:1,expires:1},Error::Invalid);}
    b.execute(101,1,offer(25,701)).unwrap();
    reject(&mut b,103,2,Command::Accept{offer:1},Error::Unauthorized);
    reject(&mut b,102,2,Command::Accept{offer:1},Error::Funds);
    assert_eq!(b.reserved(9,1),25);
    for amount in [-1,0,501] {let e=if amount>0 {Error::Funds}else{Error::Invalid};reject(&mut b,101,2,Command::Contribute{firm:9,amount},e);}
}
#[test] fn overflow_rolls_back_after_partial_distribution_work() {
    let mut b=fixture();b.cash.insert(2,i64::MAX);b.initial=b.cash.values().map(|&v|i128::from(v)).sum();
    b.firms.get_mut(&9).unwrap().owners=BTreeMap::from([(1,50),(2,50)]);
    let before=b.snapshot();assert_eq!(b.scenario_distribution(1,9,2),Err(Error::Overflow));assert_eq!(b.snapshot(),before);
    b.cash.insert(1,i64::MAX);b.initial=b.cash.values().map(|&v|i128::from(v)).sum();
    b.execute(101,1,offer(1,1)).unwrap();reject(&mut b,102,2,Command::Accept{offer:1},Error::Overflow);
}
#[test] fn maximum_share_and_cash_arithmetic() {
    let mut b=fixture();b.cash.insert(10,i64::MAX);b.cash.insert(1,0);b.cash.insert(2,0);b.initial=b.cash.values().map(|&v|i128::from(v)).sum();
    let f=b.firms.get_mut(&9).unwrap();f.issued=u64::MAX;f.owners=BTreeMap::from([(1,u64::MAX-1),(2,1)]);
    let before=b.clone();let r=b.scenario_distribution(1,9,i64::MAX).unwrap();reconcile(&before,&b,&r);assert_eq!(b.cash(10),Some(0));assert_eq!(b.cash(1),Some(i64::MAX));assert_eq!(b.cash(2),Some(0));
}
#[test] fn reserved_snapshot_restore_and_future_replay() {
    let mut a=fixture();a.execute(101,1,offer(25,200)).unwrap();let bytes=a.snapshot();let mut b=Book::restore(&bytes).unwrap();assert_eq!(b.snapshot(),bytes);
    let x=a.execute(102,2,Command::Accept{offer:1}).unwrap();let y=b.execute(102,2,Command::Accept{offer:1}).unwrap();assert_eq!(x,y);assert_eq!(a.snapshot(),b.snapshot());
    a.advance_day(3,10).unwrap();b.advance_day(3,10).unwrap();assert_eq!(a,b);
}
#[test] fn malformed_saves_are_rejected_without_panics() {
    let b=fixture();let bytes=b.snapshot();
    for end in 0..bytes.len() {assert!(Book::restore(&bytes[..end]).is_err());}
    let mut bad=bytes.clone();bad.push(0);assert!(Book::restore(&bad).is_err());
    let mut bad=bytes.clone();bad[0]=0;assert!(Book::restore(&bad).is_err());
    let mut bad=bytes.clone();bad[36..44].copy_from_slice(&u64::MAX.to_le_bytes());assert!(Book::restore(&bad).is_err());
    let mut bad=bytes;bad[52..60].copy_from_slice(&u64::MAX.to_le_bytes());assert!(Book::restore(&bad).is_err());
}
#[test] fn invalid_initial_ownership_and_controller_maps() {
    let b=fixture();let cash:Vec<_>=b.cash.into_iter().collect();let f=b.firms[&9].clone();
    assert!(Book::new(vec![(1,0),(1,0)],vec![],vec![]).is_err());
    assert!(Book::new(cash.clone(),vec![(1,1),(1,2)],vec![(9,f.clone())]).is_err());
    assert!(Book::new(cash.clone(),vec![(1,10)],vec![(9,f.clone())]).is_err());
    for owners in [BTreeMap::from([(10,100)]),BTreeMap::from([(1,99)]),BTreeMap::from([(1,u64::MAX),(2,1)])] {
        let mut x=f.clone();x.owners=owners;assert!(Book::new(cash.clone(),vec![],vec![(9,x)]).is_err());
    }
}
#[test] fn exhaustive_small_rounding_conserves_and_matches_quota() {
    for a in 1..8 {for c in 1..8 {for amount in 1..32 {
        let mut b=fixture();let f=b.firms.get_mut(&9).unwrap();f.issued=a+c;f.owners=BTreeMap::from([(1,a),(2,c)]);
        let before=b.clone();let r=b.scenario_distribution(1,9,amount).unwrap();reconcile(&before,&b,&r);
        for (id,units) in [(1,a),(2,c)] {let got=b.cash[&id]-before.cash[&id];let floor=amount*(units as i64)/((a+c) as i64);assert!(got==floor||got==floor+1);}
    }}}
}
