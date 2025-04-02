
use ::rand::{rngs::StdRng,Rng,prelude::SliceRandom};

use crate::routing::{prelude::*,SourceRouting,SourceAdaptiveRouting};
use crate::config_parser::ConfigurationValue;
use crate::topology::prelude::*;


/// !!! only for internal use !!!
///Build a table containing all the paths up of length `maximum_length`.
///`path_table[length-1][source][target][path_index][hop_index]=router_index`.
fn compute_path_table(topology:&dyn Topology, maximum_length:usize, only_minimal:bool, amount_to_search:Option<usize>) -> Vec<Vec<Vec<Vec<Vec<usize>>>>>
{
	let n=topology.num_routers();
	// Adapted from /home/cristobal/CGQRIQF/Javi/get_paths
	let mut path_table:Vec<Vec<Vec<Vec<Vec<usize>>>>>=vec![vec![vec![vec![];n];n];maximum_length];
	let mut path=Vec::with_capacity(maximum_length);
	//let mut count=0;
	//Add going to the neighbours as loopless paths of length 1.
	for source in 0..n
	{
		path.push(source);
		let num_ports=topology.ports(source);
		//nbors=neighbour(source)
		for port in 0..num_ports
		{
			if let (Location::RouterPort{router_index:target,router_port:_},_link_class)=topology.neighbour(source,port)
			{
				//if distance-1==topology.distance(router_index,target_router)
				//{
				//	r.extend((0..num_virtual_channels).map(|vc|(i,vc)));
				//}
				//path.push(target);
				//path_table[0][source][target].push(path.clone());
				let mut copy=path.clone();
				copy.push(target);
				copy.shrink_to_fit();
				path_table[0][source][target].push(copy);
				//count+=1;
				//path.pop();
				//println!("{},{} -> {}",source,port,target);
			}
		}
		//println!("{} has {} neighbours",source,count);
		//count=0;
		path.pop();
	}
	let mut previous_amount : Vec<Vec<usize>>  = if amount_to_search == None { vec![] } else { vec![vec![0;n];n] };
	//Add the loopless paths of longer lengths.
	//for(l=2;l<=diam;l++)
	for l in 2..maximum_length+1
	{
		let (short,long)=path_table.split_at_mut(l-1);
		let using=&mut short[l-2];
		let building=&mut long[0];
		for source in 0..n
		{
			//println!("l={} diam={} source={} count={}\n",l,diam,source,count);
			for target in 0..n
			{
				if only_minimal
				{
					let d=topology.distance(source,target);
					if d!=l-1
					{
						//Since it is minimum.
						continue;
					}
				}
				let num_ports=topology.ports(target);
				//nbors=neighbours(target);
				//for(path:path_table[l-2][source][target])
				//for path in &mut path_table[l-2][source][target]
				for path in &mut using[source][target]
				{
					//We modify the path inside the collection, but at the end we leave it as it was.
					//for(dn:nbors)
					for port in 0..num_ports
					{
						if let (Location::RouterPort{router_index:dn,router_port:_},_link_class)=topology.neighbour(target,port)
						{
							if let Some(cutoff) = amount_to_search
							{
								if previous_amount[source][dn]>=cutoff
								{
									//no need for more paths
									continue;
								}
							}
							if path.contains(&dn)
							{
								//Discard loops.
								continue;
							}
							//path.push(dn);
							//path_table[l-1][source][dn].push(path.to_vec());
							//building[source][dn].push(path.to_vec());
							let mut copy=path.to_vec();
							copy.push(dn);
							copy.shrink_to_fit();
							building[source][dn].push(copy);
							//count+=1;
							//path.pop();
						}
					}
				}
			}
			//update amounts
			if let Some(_) = amount_to_search
			{
				for target in 0..n
				{
					previous_amount[source][target] += building[source][target].len();
				}
			}
		}
		//if let Some(cutoff) = amount_to_search
		//{
		//	let mut all_above=true;
		//	for source in 0..n
		//	{
		//		for target in 0..n
		//		{
		//			let count:usize = (0..l).map(|x|path_table[x][source][target].len()).sum();
		//			if count<cutoff
		//			{
		//				//go to next iteration
		//				all_above=false;
		//				break;
		//			}
		//		}
		//		if !all_above
		//		{
		//			//go to next iteration
		//			break;
		//		}
		//	}
		//	if all_above
		//	{
		//		//we can end now
		//		break; 
		//	}
		//}
	}
	path_table
}

/// !!! only for internal use !!!
///Use the shortest path from origin to destination, selecting the path at injection
///A random path selected uniformly among all minimal paths.
#[derive(Debug)]
pub struct UniformShortest
{
	///A precomputed table for the paths
	///`paths[source][target][path_index][hop_index]=router`
	paths: Vec<Vec<Vec<Vec<usize>>>>,
}

/// !!! only for internal use !!!
impl SourceRouting for UniformShortest
{
	fn initialize(&mut self, topology:&dyn Topology, _rng: &mut StdRng)
	{
		let diam=topology.diameter();
		let n=topology.num_routers();
		let mut path_table=compute_path_table(topology,diam,true,None);
		self.paths=vec![vec![vec![];n];n];
		for source in 0..n
		{
			for target in 0..n
			{
				let d=topology.distance(source,target);
				if d>0
				{
					self.paths[source][target]=path_table[d-1][source][target].clone();
					path_table[d-1][source][target].clear();
				}
			}
		}
	}
	fn get_paths(&self, source:usize, target:usize) -> &Vec<Vec<usize>>
	{
		&self.paths[source][target]
	}
}

/// !!! only for internal use !!!
impl UniformShortest
{
	pub fn new(arg: RoutingBuilderArgument) -> UniformShortest
	{
		//let mut order=None;
		//let mut servers_per_router=None;
		if let &ConfigurationValue::Object(ref cv_name, ref cv_pairs)=arg.cv
		{
			if cv_name!="UniformShortest"
			{
				panic!("A UniformShortest must be created from a `UniformShortest` object not `{}`",cv_name);
			}
			for &(ref name,ref _value) in cv_pairs
			{
				//match name.as_ref()
				match AsRef::<str>::as_ref(&name)
				{
					//"order" => match value
					//{
					//	&ConfigurationValue::Array(ref a) => order=Some(a.iter().map(|v|match v{
					//		&ConfigurationValue::Number(f) => f as usize,
					//		_ => panic!("bad value in order"),
					//	}).collect()),
					//	_ => panic!("bad value for order"),
					//}
					"legend_name" => (),
					_ => panic!("Nothing to do with field {} in UniformShortest",name),
				}
			}
		}
		else
		{
			panic!("Trying to create a UniformShortest from a non-Object");
		}
		//let order=order.expect("There were no order");
		// FIXME: It needs the topology to compute the paths.
		UniformShortest{
			paths: vec![],
		}
	}
}

/// !!! only for internal use !!!
///Use any path from origin to destination with length bounded by a constant, selecting the path at injection.
///A random path selected uniformly among all available paths.
#[derive(Debug)]
pub struct AllPaths
{
	///The maximum length up to which is allowed to create paths.
	maximum_length: usize,
	///A precomputed table for the paths
	///`paths[source][target][path_index][hop_index]=router`
	paths: Vec<Vec<Vec<Vec<usize>>>>,
}

/// !!! only for internal use !!!
impl SourceRouting for AllPaths
{
	fn initialize(&mut self, topology:&dyn Topology, _rng: &mut StdRng)
	{
		let n=topology.num_routers();
		let mut path_table=compute_path_table(topology,self.maximum_length,false,None);
		self.paths=vec![vec![vec![];n];n];
		for source in 0..n
		{
			for target in 0..n
			{
				//let d=topology.distance(source,target);
				for d in 0..self.maximum_length
				{
					//self.paths[source][target]=path_table[d][source][target].clone();
					//path_table[d][source][target].clear();
					self.paths[source][target].append(&mut path_table[d][source][target]);
				}
			}
		}
	}
	fn get_paths(&self, source:usize, target:usize) -> &Vec<Vec<usize>>
	{
		&self.paths[source][target]
	}
}

/// !!! only for internal use !!!
impl AllPaths
{
	pub fn new(arg: RoutingBuilderArgument) -> AllPaths
	{
		//let mut order=None;
		//let mut servers_per_router=None;
		let mut maximum_length=None;
		if let &ConfigurationValue::Object(ref cv_name, ref cv_pairs)=arg.cv
		{
			if cv_name!="AllPaths"
			{
				panic!("A AllPaths must be created from a `AllPaths` object not `{}`",cv_name);
			}
			for &(ref name,ref value) in cv_pairs
			{
				//match name.as_ref()
				match AsRef::<str>::as_ref(&name)
				{
					//"order" => match value
					//{
					//	&ConfigurationValue::Array(ref a) => order=Some(a.iter().map(|v|match v{
					//		&ConfigurationValue::Number(f) => f as usize,
					//		_ => panic!("bad value in order"),
					//	}).collect()),
					//	_ => panic!("bad value for order"),
					//}
					"maximum_length" => match value
					{
						&ConfigurationValue::Number(f) => maximum_length=Some(f as usize),
						_ => panic!("bad value for maximum_length"),
					}
					"legend_name" => (),
					_ => panic!("Nothing to do with field {} in AllPaths",name),
				}
			}
		}
		else
		{
			panic!("Trying to create a AllPaths from a non-Object");
		}
		let maximum_length=maximum_length.expect("There were no maximum_length");
		AllPaths{
			maximum_length,
			paths: vec![],
		}
	}
}

/// !!! only for internal use !!!
///Use some amount of the shortest paths from origin to destination, selecting the path at injection.
///A random path selected uniformly among all available paths.
#[derive(Debug)]
pub struct KShortestPaths
{
	///The number of shortest paths we compute for each pair.
	amount_of_paths: usize,
	///A precomputed table for the paths
	///`paths[source][target][path_index][hop_index]=router`
	paths: Vec<Vec<Vec<Vec<usize>>>>,
	///To choose which k paths to have in the pool.
	method: KSPMethod,
	///(Optional): The maximum length path to consider.
	max_length: usize,
}

/// !!! only for internal use !!!
///The variants as shown in "Multi-Path Routing in the Jellyfish Network"
/// The vanilla (KSP) is the method `Truncate`
/// The randomized (rKSP) is the method `Randomize`
/// Their edge-disjoint (EDKSP) is the method `TruncatedSuccesiveDisjoint`
/// Their randomized edge-disjoint (rEDKSP) is the method `RandomizedSuccesiveDisjoint`
#[derive(Debug)]
pub enum KSPMethod
{
	Truncate,
	Randomize,
	TruncatedSuccesiveDisjoint,
	RandomizedSuccesiveDisjoint,
}

/// !!! only for internal use !!!
impl KSPMethod
{
	fn new(name:&str) -> Result<KSPMethod,()>
	{
		use KSPMethod::*;
		match name
		{
			"Truncate" => Ok(Truncate),
			"Randomize" => Ok(Randomize), 
			"TruncatedSuccesiveDisjoint" => Ok(TruncatedSuccesiveDisjoint),
			"RandomizedSuccesiveDisjoint" => Ok(RandomizedSuccesiveDisjoint),
			_ => Err(()),
		}
	}
}

/// !!! only for internal use !!!
impl SourceRouting for KShortestPaths
{
	fn initialize(&mut self, topology:&dyn Topology, rng: &mut StdRng)
	{
		let diam=topology.diameter();
		if self.max_length == 0
		{
			self.max_length = diam*2;
		}
		let n=topology.num_routers();
		self.paths=vec![vec![vec![];n];n];
		use KSPMethod::*;
		let randomize = match self.method
		{
			Randomize | RandomizedSuccesiveDisjoint => true,
			Truncate | TruncatedSuccesiveDisjoint => false,
		};
		match self.method
		{
			Truncate | Randomize => {
				let mut path_table=compute_path_table(topology,self.max_length,false,Some(self.amount_of_paths));
				for source in 0..n
				{
					for target in 0..n
					{
						let mut count=0;
						for d in 0..path_table.len()
						{
							//self.paths[source][target]=path_table[d][source][target].clone();
							//path_table[d][source][target].clear();
							let x=&mut path_table[d][source][target];
							let plus=x.len();
							if count+plus>self.amount_of_paths
							{
								if randomize{
									x.shuffle(rng);
								}
								x.truncate(self.amount_of_paths-count);
								count=self.amount_of_paths;
							}
							else
							{
								count+=plus;
							}
							self.paths[source][target].append(x);
							if count==self.amount_of_paths
							{
								break;
							}
						}
					}
				}
			},
			TruncatedSuccesiveDisjoint | RandomizedSuccesiveDisjoint => {
				for source in 0..n
				{
					for target in 0..n
					{
						let pool = &mut self.paths[source][target];
						//list of remaining adjacencies
						let mut adjs = vec![vec![];n];
						for index in 0..n
						{
							for NeighbourRouterIteratorItem{neighbour_router:neighbour_index,..} in topology.neighbour_router_iter(index)
							{
								adjs[index].push(neighbour_index);
							}
						}
						while pool.len() < self.amount_of_paths
						{
							//Look for another edge-disjoint shortest path
							//run specialized BFS
							#[allow(non_snake_case)]
							let mut R=vec![<usize>::max_value();n];
							R[source]=0;
							//let mut queue=vec![0;n];
							let mut queue=vec![0;n];
							let mut queue_read_index=0;//Next to read
							let mut queue_write_index=1;//Next to write
							queue[0]=source;
							while queue_read_index<queue_write_index
							{
								let best=queue[queue_read_index];
								queue_read_index+=1;
								for &neighbour_index in adjs[best].iter()
								{
									let alt=R[best].saturating_add(1);
									if alt > R[target]
									{
										//a bit quick skip
										continue;
									}
									if alt<R[neighbour_index]
									{
										R[neighbour_index]=alt;
										queue[queue_write_index]=neighbour_index;
										queue_write_index+=1;
									}
								}
							}
							if R[target] == <usize>::max_value()
							{
								panic!("Could not find {}-th edge-disjoint path from {} to {}",pool.len(),source,target);
							}
							//build the candidate paths
							let mut candidates=vec![ vec![target] ];
							for dist in (0..R[target]).rev()
							{
								let mut next_candidates=vec![  ];
								for cand in candidates
								{
									for &previous in adjs[cand[0]].iter()
									{
										if R[previous]==dist
										{
											let mut cand_path = Vec::with_capacity(1+cand.len());
											cand_path.push(previous);
											cand_path.extend(cand.iter());
											next_candidates.push(cand_path);
											if !randomize {
												//while not randomizing we keep exactly one candidate or zero.
												break;
											}
										}
									}
								}
								candidates=next_candidates;
							}
							if candidates.len()==0
							{
								panic!("Could not find {}-th edge-disjoint path from {} to {}, but R[{}]={}",pool.len(),source,target,target,R[target]);
							}
							let selected_index = rng.gen_range(0..candidates.len());
							let selected = candidates.swap_remove(selected_index);
							//remove the adjacencies for further searchs
							for index in 0..(selected.len()-1)
							{
								let a = selected[index];
								let b = selected[index+1];
								adjs[a].retain(|x|*x!=b);
								adjs[b].retain(|x|*x!=a);
							}
							pool.push(selected);
						}
					}
				}
			},
		}
	}
	fn get_paths(&self, source:usize, target:usize) -> &Vec<Vec<usize>>
	{
		&self.paths[source][target]
	}
}

/// !!! only for internal use !!!
impl KShortestPaths
{
	pub fn new(arg: RoutingBuilderArgument) -> KShortestPaths
	{
		//let mut order=None;
		//let mut servers_per_router=None;
		let mut amount_of_paths=None;
		let mut method = None;
		let mut max_length = 0usize;
		if let &ConfigurationValue::Object(ref cv_name, ref cv_pairs)=arg.cv
		{
			if cv_name!="KShortestPaths"
			{
				panic!("A KShortestPaths must be created from a `KShortestPaths` object not `{}`",cv_name);
			}
			for &(ref name,ref value) in cv_pairs
			{
				//match name.as_ref()
				match AsRef::<str>::as_ref(&name)
				{
					//"order" => match value
					//{
					//	&ConfigurationValue::Array(ref a) => order=Some(a.iter().map(|v|match v{
					//		&ConfigurationValue::Number(f) => f as usize,
					//		_ => panic!("bad value in order"),
					//	}).collect()),
					//	_ => panic!("bad value for order"),
					//}
					"amount_of_paths" => match value
					{
						&ConfigurationValue::Number(f) => amount_of_paths=Some(f as usize),
						_ => panic!("bad value for amount_of_paths"),
					}
					"method" => match value{
						&ConfigurationValue::Object(ref method_cv_name, ref _method_cv_pairs) => method=Some(KSPMethod::new(method_cv_name).unwrap_or_else(|_|panic!("illegal name {} for KSP method",method_cv_name))),
						_ => panic!("bad value for method"),
					},
					"max_length" => match value
					{
						&ConfigurationValue::Number(f) => max_length=f as usize,
						_ => panic!("bad value for max_length"),
					}
					"legend_name" => (),
					_ => panic!("Nothing to do with field {} in KShortestPaths",name),
				}
			}
		}
		else
		{
			panic!("Trying to create a KShortestPaths from a non-Object");
		}
		let amount_of_paths=amount_of_paths.expect("There were no amount_of_paths");
		let method=method.expect("There were no method");
		KShortestPaths{
			amount_of_paths,
			paths: vec![],
			method,
			max_length,
		}
	}
	pub fn new_adaptive(arg: RoutingBuilderArgument) -> SourceAdaptiveRouting
	{
		//let mut order=None;
		//let mut servers_per_router=None;
		let mut amount_of_paths=None;
		let mut method = None;
		let mut adaptive_amount=None;
		let mut max_length=None;
		if let &ConfigurationValue::Object(ref cv_name, ref cv_pairs)=arg.cv
		{
			if cv_name!="KShortestPathsAdaptive"
			{
				panic!("A KShortestPathsAdaptive must be created from a `KShortestPathsAdaptive` object not `{}`",cv_name);
			}
			for &(ref name,ref value) in cv_pairs
			{
				//match name.as_ref()
				match AsRef::<str>::as_ref(&name)
				{
					//"order" => match value
					//{
					//	&ConfigurationValue::Array(ref a) => order=Some(a.iter().map(|v|match v{
					//		&ConfigurationValue::Number(f) => f as usize,
					//		_ => panic!("bad value in order"),
					//	}).collect()),
					//	_ => panic!("bad value for order"),
					//}
					"amount_of_paths" => match value
					{
						&ConfigurationValue::Number(f) => amount_of_paths=Some(f as usize),
						_ => panic!("bad value for amount_of_paths"),
					}
					"method" => match value{
						&ConfigurationValue::Object(ref method_cv_name, ref _method_cv_pairs) => method=Some(KSPMethod::new(method_cv_name).unwrap_or_else(|_|panic!("illegal name {} for KSP method",method_cv_name))),
						_ => panic!("bad value for method"),
					},
					"adaptive_amount" => match value
					{
						&ConfigurationValue::Number(f) => adaptive_amount=Some(f as usize),
						_ => panic!("bad value for adaptive_amount"),
					},
					"max_length" => match value
					{
						&ConfigurationValue::Number(f) => max_length=Some(f as usize),
						_ => panic!("bad value for max_length"),
					}
					"legend_name" => (),
					_ => panic!("Nothing to do with field {} in KShortestPathsAdaptive",name),
				}
			}
		}
		else
		{
			panic!("Trying to create a KShortestPathsAdaptive from a non-Object");
		}
		let amount_of_paths=amount_of_paths.expect("There were no amount_of_paths");
		let method=method.expect("There were no method");
		let adaptive_amount=adaptive_amount.expect("There were no adaptive_amount");
		let routing = KShortestPaths{
			amount_of_paths,
			paths: vec![],
			method,
			max_length: max_length.unwrap_or(0),
		};
		SourceAdaptiveRouting{
			routing: Box::new(routing),
			amount:adaptive_amount,
		}
	}
}

