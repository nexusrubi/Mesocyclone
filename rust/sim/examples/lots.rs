use sim::plan::ALL;
fn main(){ let mut m=std::collections::BTreeMap::<String,Vec<(f64,f64)>>::new(); for p in ALL.iter(){ for l in &p.lots { m.entry(format!("{:?}",l.what)).or_default().push(l.size);} }
 for (k,mut v) in m { v.sort_by(|a,b|(a.0*a.1).total_cmp(&(b.0*b.1))); let n=v.len(); println!("{k} {n}: {}",(0..=10).map(|i|{let s=v[(n-1)*i/10];format!("{:.0}x{:.0}",s.0,s.1)}).collect::<Vec<_>>().join(" ")); }
 println!("{:?}",ALL.iter().map(|p|(p.name.clone(),p.lots.len())).collect::<Vec<_>>()); }
