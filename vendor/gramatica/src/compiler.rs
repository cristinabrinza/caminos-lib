extern crate gramatica;
use std::cmp::Ordering;
use gramatica::{Associativity,EarleyKind,State,Parser,ParsingTablesTrait};
use std::env;
use std::fs::File;
use std::io::prelude::*;
use std::rc::Rc;
use std::collections::HashMap;
use std::fmt::{self,Display,Formatter};
#[derive(Clone,Debug,PartialEq)]
enum PatKind{
Fixme,
Underscore,
Ref(Rc<PatKind>),
RefMut(Rc<PatKind>),
Void,
Tuple(Vec<PatKind>),
Path(PathKind),
EnumEmpty(Rc<Token>),
Enum(Rc<Token>,Vec<PatKind>),
BindedIdent(BindKind,String),
Identifier(String,Rc<PatKind>),
}

#[derive(Clone,Debug,PartialEq)]
enum TyKind{
Fixme,
Underscore,
Ref(Rc<TyKind>),
RefMut(Rc<TyKind>),
RefLifetime(String,bool,Rc<TyKind>),
Void,
Path(PathWKind),
Tuple(Vec<TyLf>),
}

#[derive(Clone,Debug,PartialEq)]
enum ExprKind{
Fixme,
Single(Rc<Token>),
Member(Rc<ExprKind>,PathKind),
Index(Rc<ExprKind>,Option<Rc<ExprKind>>),
Call(Rc<ExprKind>,Vec<ExprKind>),
Parentheses(Vec<ExprKind>),
Infix(Rc<ExprKind>,Rc<Token>,Rc<ExprKind>),
Ref(Rc<ExprKind>),
RefMut(Rc<ExprKind>),
Prefix(Rc<Token>,Rc<ExprKind>),
Lambda(Vec<(PatKind,Option<TyLf>)>,Option<TyKind>,Rc<ExprKind>),
Struct(PathKind,Vec<(String,Option<ExprKind>)>),
Range(Option<Rc<ExprKind>>,Option<Rc<ExprKind>>),
Return(Option<Rc<ExprKind>>),
Break(Option<String>),
}

#[derive(Clone,Debug,PartialEq)]
enum StmtKind{
Let(PatKind,Option<TyLf>,Option<ExprKind>),
Item(Vec<AttrKind>,ItemKind),
Block(Vec<AttrKind>,Rc<Token>),
Expr(Vec<AttrKind>,ExprKind),
Empty,
}

#[derive(Clone,Debug,PartialEq)]
enum AttrKind{
Documentation(String),
Flag(String),
Value(String,Rc<Token>),
Sequence(String,Vec<AttrKind>),
}

#[derive(Clone,Debug,PartialEq)]
enum PathKind{
Fixme,
Ident(String),
Super,
Absolute(Rc<PathKind>),
FromSelf(Rc<PathKind>),
StepIdent(Rc<PathKind>,String),
StepSuper(Rc<PathKind>),
GenericArgs(Rc<PathKind>,Vec<TyLf>),
Literal(Rc<Token>),
}

#[derive(Clone,Debug,PartialEq)]
#[allow(dead_code)]
enum PathWKind{
Fixme,
Ident(String),
IdentGeneric(String,Vec<TyLf>),
Function(String,Vec<TyLf>,Rc<Token>),
StepIdent(Rc<PathWKind>,String),
StepIdentGeneric(Rc<PathWKind>,String,Vec<TyLf>),
StepFunction(Rc<PathWKind>,String,Vec<TyLf>,Rc<Token>),
}

#[derive(Clone,Debug,PartialEq)]
#[allow(dead_code)]
enum PathNKind{
Fixme,
Ident(String),
AbsoluteIdent(String),
FromSelf,
AbsoluteSelf,
Super,
AbsoluteSuper,
Step(Rc<PathNKind>,String),
}

#[derive(Clone,Debug,PartialEq)]
enum ViewKind{
Fixme,
Path(PathNKind,Option<String>),
All(Option<PathNKind>),
Selection(Option<PathNKind>,Vec<String>),
ExternCrate(String,Option<String>),
}

#[derive(Clone,Debug,PartialEq)]
enum BindKind{
Ref,
RefMut,
Mut,
}

#[derive(Clone,Debug,PartialEq)]
enum ItemKind{
Fixme,
Macro(Rc<Token>,Option<Rc<Token>>,Rc<Token>),
FN(String,Vec<String>,Vec<String>,Vec<(PatKind,TyLf)>,Option<TyKind>,Vec<StmtKind>,Option<ExprKind>),
Method(String,Vec<String>,Vec<String>,bool,bool,bool,Option<TyLf>,Vec<(PatKind,TyLf)>,Option<TyKind>,Vec<StmtKind>,Option<ExprKind>),
Terminal(String,Option<Rc<Token>>,Vec<ItemKind>),
Nonterminal(String,Option<Rc<Token>>,Vec<Rc<Token>>),
View(ViewKind),
Enum(String,Vec<String>,Vec<String>,Vec<(String,Vec<TyLf>)>),
Impl(Vec<String>,Vec<String>,Option<PathWKind>,TyLf,Vec<ItemKind>),
Struct(String,Vec<String>,Vec<String>,Vec<(String,TyLf)>),
}

#[derive(Clone,Debug,PartialEq)]
enum TyLf{
Type(TyKind),
Lifetime(String),
}

#[allow(unused)]
impl Display for PatKind {
fn fmt(&self,f:&mut Formatter)->fmt::Result{
match self { & PatKind::Fixme => write!(f , " FIXME "), & PatKind::Underscore => write!(f , "_"), & PatKind::Ref(ref kind) => write!(f , "& {}" , kind), & PatKind::RefMut(ref kind) => write!(f , "&mut {}" , kind), & PatKind::Void => write!(f , "()"), & PatKind::Tuple(ref tuple) => write!(f , "({})" , tuple . iter () . map (| p | p . to_string ()) . collect :: < Vec < String >  > () . join (",")), & PatKind::Path(ref token) => write!(f , "{}" , token), & PatKind::EnumEmpty(ref name) => write!(f , "{}" , name), & PatKind::Enum(ref name,ref tuple) => write!(f , "{}({})" , name , tuple . iter () . map (| p | p . to_string ()) . collect :: < Vec < String >  > () . join (",")), & PatKind::BindedIdent(BindKind::Ref,ref string) => write!(f , "ref {}" , string), & PatKind::BindedIdent(BindKind::RefMut,ref string) => write!(f , "ref mut {}" , string), & PatKind::BindedIdent(BindKind::Mut,ref string) => write!(f , "mut {}" , string), & PatKind::Identifier(ref name,ref string) => write!(f , "{} @ {}" , name , string), }
}

}

#[allow(unused)]
impl Display for TyKind {
fn fmt(&self,f:&mut Formatter)->fmt::Result{
match self { & TyKind::Fixme => write!(f , " FIXME "), & TyKind::Underscore => write!(f , "_"), & TyKind::Ref(ref kind) => write!(f , "& {}" , kind), & TyKind::RefMut(ref kind) => write!(f , "&mut {}" , kind), & TyKind::RefLifetime(ref lifetime,true,ref kind) => write!(f , "&{} mut {}" , lifetime , kind), & TyKind::RefLifetime(ref lifetime,false,ref kind) => write!(f , "&{} {}" , lifetime , kind), & TyKind::Void => write!(f , "()"), & TyKind::Path(ref path) => write!(f , "{}" , path), & TyKind::Tuple(ref list) => write!(f , "({})" , list . iter () . map (| t | t . to_string ()) . collect :: < Vec < String >  > () . join (",")), }
}

}

#[allow(unused)]
impl Display for ExprKind {
fn fmt(&self,f:&mut Formatter)->fmt::Result{
match self { & ExprKind::Fixme => write!(f , " FIXME "), & ExprKind::Single(ref token) => write!(f , "{}" , token), & ExprKind::Member(ref kind,ref path) => write!(f , "{}.{}" , kind , path), & ExprKind::Index(ref object,None) => write!(f , "{}[]" , object), & ExprKind::Index(ref object,Some(ref index)) => write!(f , "{}[{}]" , object , index), & ExprKind::Call(ref function,ref arguments) => write!(f , "{}({})" , function , arguments . iter () . map (| x | x . to_string ()) . collect :: < Vec < String >  > () . join (",")), & ExprKind::Parentheses(ref list) => write!(f , "({})" , list . iter () . map (| x | x . to_string ()) . collect :: < Vec < String >  > () . join (",")), & ExprKind::Infix(ref left,ref symbol,ref right) => write!(f , "{} {} {}" , left , symbol , right), & ExprKind::Ref(ref expr) => write!(f , "&{}" , expr), & ExprKind::RefMut(ref expr) => write!(f , "&mut {}" , expr), & ExprKind::Prefix(ref symbol,ref expr) => write!(f , "{} {}" , symbol , expr), & ExprKind::Lambda(ref args,ref ot,ref expr) => write!(f , "|{}|{}{}" , args . iter () . map (| & (ref pat , ref opt) | match opt {& None => pat . to_string () , & Some (ref t) => format ! ("{}:{}" , pat , t) ,}) . collect :: < Vec < String >  > () . join (",") , match ot {& None => String :: from ("") , & Some (ref t) => t . to_string () ,} , expr), & ExprKind::Struct(ref path,ref initializations) => write!(f , "{}{{{}}}" , path , initializations . iter () . map (| & (ref s , ref oe) | match oe {& None => format ! ("{}," , s) , & Some (ref e) => format ! ("{}:{}," , s , e) ,}) . collect :: < Vec < String >  > () . join ("\n")), & ExprKind::Range(Some(ref left),None) => write!(f , "{}.." , left), & ExprKind::Range(Some(ref left),Some(ref right)) => write!(f , "{}..{}" , left , right), & ExprKind::Range(None,Some(ref right)) => write!(f , "..{}" , right), & ExprKind::Range(None,None) => write!(f , ".."), & ExprKind::Return(None) => write!(f , "return"), & ExprKind::Return(Some(ref expr)) => write!(f , "return {}" , expr), & ExprKind::Break(None) => write!(f , "break"), & ExprKind::Break(Some(ref string)) => write!(f , "break {}" , string), }
}

}

#[allow(unused)]
impl Display for StmtKind {
fn fmt(&self,f:&mut Formatter)->fmt::Result{
match self { & StmtKind::Let(ref pattern,ref option_type,ref option_expr) => {write!(f , "let {}" , pattern).unwrap();
if let & Some(ref t)=option_type {write!(f , ":{}" , t).unwrap();}
if let & Some(ref e)=option_expr {write!(f , "={}" , e).unwrap();} write!(f , ";")}, & StmtKind::Item(ref attrs,ref token) => write!(f , "{}" , token), & StmtKind::Block(ref attrs,ref token) => write!(f , "{}" , token), & StmtKind::Expr(ref attrs,ref token) => write!(f , "{};" , token), & StmtKind::Empty => write!(f , ";"), }
}

}

impl AttrKind {
fn simple_to_string(&self)->String{
match self { & AttrKind::Documentation(ref string) => string.clone(), & AttrKind::Flag(ref string) => string.clone(), & AttrKind::Value(ref string,ref token) => format!("{}={}" , string , token), & AttrKind::Sequence(ref string,ref attributes) => format!("{}({})" , string , attributes . iter () . map (| x | x . simple_to_string ()) . collect :: < Vec < String >  > () . join (",")), }
}

}

#[allow(unused)]
impl Display for AttrKind {
fn fmt(&self,f:&mut Formatter)->fmt::Result{
match self { & AttrKind::Documentation(ref string) => write!(f , "{}" , string), & AttrKind::Flag(ref string) => write!(f , "#[{}]" , string), & AttrKind::Value(ref string,ref token) => write!(f , "#[{}={}]" , string , token), & AttrKind::Sequence(ref string,ref attributes) => write!(f , "#[{}({})]" , string , attributes . iter () . map (| x | x . simple_to_string ()) . collect :: < Vec < String >  > () . join (",")), }
}

}

#[allow(unused)]
impl Display for PathKind {
fn fmt(&self,f:&mut Formatter)->fmt::Result{
match self { & PathKind::Fixme => write!(f , "::fixme::"), & PathKind::Ident(ref string) => write!(f , "{}" , string), & PathKind::Super => write!(f , "super"), & PathKind::Absolute(ref path) => write!(f , "::{}" , path), & PathKind::FromSelf(ref path) => write!(f , "self::{}" , path), & PathKind::StepIdent(ref path,ref string) => write!(f , "{}::{}" , path , string), & PathKind::StepSuper(ref path) => write!(f , "{}::super" , path), & PathKind::GenericArgs(ref path,ref ga) => write!(f , "{}::<{}>" , path , ga . iter () . map (| x | x . to_string ()) . collect :: < Vec < String >  > () . join (",")), & PathKind::Literal(ref token) => write!(f , "{}" , token), }
}

}

#[allow(unused)]
impl Display for PathWKind {
fn fmt(&self,f:&mut Formatter)->fmt::Result{
match self { & PathWKind::Fixme => write!(f , "::fixme::"), & PathWKind::Ident(ref string) => write!(f , "{}" , string), & PathWKind::IdentGeneric(ref string,ref gens) => write!(f , "{}<{}>" , string , gens . iter () . map (| g | g . to_string ()) . collect :: < Vec < String >  > () . join (",")), & PathWKind::Function(ref string,ref arguments,ref t_return_type) => write!(f , "{}({}){}" , string , arguments . iter () . map (| x | x . to_string ()) . collect :: < Vec < String >  > () . join (",") , t_return_type), & PathWKind::StepIdent(ref path,ref string) => write!(f , "{}::{}" , path , string), & PathWKind::StepIdentGeneric(ref path,ref string,ref gens) => write!(f , "{}::{}<{}>" , path , string , gens . iter () . map (| g | g . to_string ()) . collect :: < Vec < String >  > () . join (",")), & PathWKind::StepFunction(ref path,ref string,ref arguments,ref t_return_type) => write!(f , "{}::{}({}){}" , path , string , arguments . iter () . map (| x | x . to_string ()) . collect :: < Vec < String >  > () . join (",") , t_return_type), }
}

}

#[allow(unused)]
impl Display for PathNKind {
fn fmt(&self,f:&mut Formatter)->fmt::Result{
match self { & PathNKind::Fixme => write!(f , "::fixme::"), & PathNKind::Ident(ref string) => write!(f , "{}" , string), & PathNKind::AbsoluteIdent(ref string) => write!(f , "::{}" , string), & PathNKind::FromSelf => write!(f , "self"), & PathNKind::AbsoluteSelf => write!(f , "::self"), & PathNKind::Super => write!(f , "super"), & PathNKind::AbsoluteSuper => write!(f , "::super"), & PathNKind::Step(ref path,ref string) => write!(f , "{}::{}" , path , string), }
}

}

#[allow(unused)]
impl Display for ViewKind {
fn fmt(&self,f:&mut Formatter)->fmt::Result{
match self { & ViewKind::Fixme => write!(f , "view fixme;"), & ViewKind::Path(ref path,None) => write!(f , "use {};" , path), & ViewKind::Path(ref path,Some(ref string)) => write!(f , "use {} as {};" , path , string), & ViewKind::All(None) => write!(f , "use *;"), & ViewKind::All(Some(ref path)) => write!(f , "use {}::*;" , path), & ViewKind::Selection(None,ref list) => write!(f , "use {{{}}};" , list . join (",")), & ViewKind::Selection(Some(ref path),ref list) => write!(f , "use {}::{{{}}};" , path , list . join (",")), & ViewKind::ExternCrate(ref name,None) => write!(f , "extern crate {};" , name), & ViewKind::ExternCrate(ref name,Some(ref string_as)) => write!(f , "extern crate {} as {};" , name , string_as), }
}

}

#[allow(unused)]
impl Display for ItemKind {
fn fmt(&self,f:&mut Formatter)->fmt::Result{
match self { & ItemKind::Fixme => write!(f , "fixme {{ }}"), & ItemKind::Macro(ref name,ref subname,ref token) => write!(f , "{}!{};" , name , token), & ItemKind::FN(ref name,ref lifetimes,ref gp,ref params,ref oret,ref block_stmts,ref block_expr) => {write!(f , "fn {}" , name).unwrap();
if (lifetimes.len() > 0) || ((gp.len()) > 0) {write!(f , "<{}>" , lifetimes . iter () . chain (gp . iter ()) . map (| x | x . clone ()) . collect :: < Vec < String >  > () . join (",")).unwrap();}
write!(f , "({})" , params . iter () . map (| & (ref p , ref t) | format ! ("{}:{}" , p , t)) . collect :: < Vec < String >  > () . join (",")).unwrap();
if let & Some(ref ret)=oret {write!(f , "->{}" , ret).unwrap();}
writeln!(f , "{{").unwrap();
for stmt in block_stmts {writeln!(f , "{}" , stmt).unwrap();}
if let & Some(ref e)=block_expr {write!(f , "{}" , e).unwrap();} writeln!(f , "}}")}, & ItemKind::Method(ref name,ref lifetimes,ref gp,has_self,q_self_has_ref,q_self_has_mut,ref o_self_type,ref params,ref oret,ref block_stmts,ref block_expr) => {write!(f , "fn {}" , name).unwrap();
if (lifetimes.len() > 0) || (gp.len() > 0) {write!(f , "<{}>" , lifetimes . iter () . chain (gp . iter ()) . map (| x | x . clone ()) . collect :: < Vec < String >  > () . join (",")).unwrap();}
write!(f , "(").unwrap();
if has_self {if q_self_has_ref {write!(f , "&").unwrap();}
if q_self_has_mut {write!(f , "mut ").unwrap();}
write!(f , "self").unwrap();
if let & Some(ref t)=o_self_type {write!(f , ":{}" , t).unwrap();}
if params.len() > 0 {write!(f , ",").unwrap();}}
write!(f , "{})" , params . iter () . map (| & (ref p , ref t) | format ! ("{}:{}" , p , t)) . collect :: < Vec < String >  > () . join (",")).unwrap();
if let & Some(ref ret)=oret {write!(f , "->{}" , ret).unwrap();}
writeln!(f , "{{").unwrap();
for stmt in block_stmts {writeln!(f , "{}" , stmt).unwrap();}
if let & Some(ref e)=block_expr {write!(f , "{}" , e).unwrap();} writeln!(f , "}}")}, & ItemKind::Terminal(_,_,_) => panic!("Should not be printing this"), & ItemKind::Nonterminal(_,_,_) => panic!("Should not be printing this"), & ItemKind::View(ref view) => write!(f , "{}" , view), & ItemKind::Enum(ref id,ref lifetimes,ref params,ref defs) => {write!(f , "enum {}" , id).unwrap();
if (lifetimes.len() > 0) || (params.len() > 0) {write!(f , "<{}>" , lifetimes . iter () . chain (params . iter ()) . map (| x | x . clone ()) . collect :: < Vec < String >  > () . join (",")).unwrap();}
writeln!(f , "{{").unwrap();
for & (ref name,ref tys) in defs {write!(f , "{}" , name).unwrap();
if tys.len() > 0 {write!(f , "({})" , tys . iter () . map (| t | t . to_string ()) . collect :: < Vec < String >  > () . join (",")).unwrap();}
writeln!(f , ",").unwrap();} writeln!(f , "}}")}, & ItemKind::Impl(ref lifetimes,ref gp,ref otrait,ref t,ref items) => {write!(f , "impl").unwrap();
if (lifetimes.len() > 0) || (gp.len() > 0) {write!(f , "<{}>" , lifetimes . iter () . chain (gp . iter ()) . map (| x | x . clone ()) . collect :: < Vec < String >  > () . join (",")).unwrap();}
if let & Some(ref tr)=otrait {writeln!(f , " {} for {} {{" , tr , t).unwrap();} else {writeln!(f , " {} {{" , t).unwrap();}
for item in items {writeln!(f , "{}" , item).unwrap();} writeln!(f , "}}")}, & ItemKind::Struct(ref name,ref lifetimes,ref gp,ref fields) => {write!(f , "struct {}" , name).unwrap();
if (lifetimes.len() > 0) || (gp.len() > 0) {write!(f , "<{}>" , lifetimes . iter () . chain (gp . iter ()) . map (| x | x . clone ()) . collect :: < Vec < String >  > () . join (",")).unwrap();}
writeln!(f , "{{").unwrap();
for & (ref name,ref ty) in fields {writeln!(f , "{}:{}," , name , ty).unwrap();} writeln!(f , "}}")}, }
}

}

#[allow(unused)]
impl Display for TyLf {
fn fmt(&self,f:&mut Formatter)->fmt::Result{
match self { & TyLf::Type(ref t) => write!(f , "{}" , t), & TyLf::Lifetime(ref string) => write!(f , "{}" , string), }
}

}

#[allow(unused)]
impl Display for Token {
fn fmt(&self,f:&mut Formatter)->fmt::Result{
match self { & Token::TySum(ref kind) => write!(f , "{}" , kind), & Token::Pat(ref kind) => write!(f , "{}" , kind), & Token::LitOrPath(ref string) => write!(f , "{}" , string), & Token::NonblockExpr(ref expr) => write!(f , "{}" , expr), & Token::PathExpr(ref string) => write!(f , "{}" , string), & Token::Block(ref stmts,None) => write!(f , "{{{}}}" , stmts . iter () . map (| s | s . to_string ()) . collect :: < Vec < String >  > () . join ("\n")), & Token::Block(ref stmts,Some(ref expr)) => write!(f , "{{{} {}}}" , stmts . iter () . map (| s | s . to_string ()) . collect :: < Vec < String >  > () . join ("\n") , expr), & Token::Equal => write!(f , "="), & Token::Lit(ref token) => write!(f , "{}" , token), & Token::LitInteger(x) => write!(f , "{}" , x), & Token::LitStr(ref string) => write!(f , "{}" , string), & Token::LitChar(c) => match c { '\'' => write!(f , "'\\\''"), '\\' => write!(f , "'\\\\'"), _ => write!(f , "'{}'" , c), }, & Token::Str(ref string) => write!(f , "{}" , string), & Token::BlockExpr(ref token) => write!(f , "{}" , token), & Token::ExprMatch(ref expr,ref clauses) => write!(f , "match {} {{ {} }}" , expr , clauses . iter () . map (| c | c . to_string ()) . collect :: < Vec < String >  > () . join (" ")), & Token::ExprIf(ref expr,ref block,None) => write!(f , "if {} {}" , expr , block), & Token::ExprIf(ref expr,ref block,Some(ref q_else_block)) => write!(f , "if {} {} else {}" , expr , block , q_else_block), & Token::ExprIfLet(ref pattern,ref expr,ref block,None) => write!(f , "if let {}={} {}" , pattern , expr , block), & Token::ExprIfLet(ref pattern,ref expr,ref block,Some(ref q_else_block)) => write!(f , "if let {}={} {} else {}" , pattern , expr , block , q_else_block), & Token::ExprFor(ref pattern,ref expr,ref block) => write!(f , "for {} in {} {}" , pattern , expr , block), & Token::ExprWhile(ref expr,ref block) => write!(f , "while {} {}" , expr , block), & Token::ExprLoop(ref block) => write!(f , "loop {}" , block), & Token::True => write!(f , "true"), & Token::False => write!(f , "false"), & Token::Ref => write!(f , "ref"), & Token::For => write!(f , "for"), & Token::Match => write!(f , "match"), & Token::If => write!(f , "if"), & Token::Else => write!(f , "else"), & Token::MacroExpr(ref token,None,ref trees) => write!(f , "{}!{}" , token , trees), & Token::DelimitedTokenTrees(ref trees) => write!(f , "{}" , trees), & Token::BracketsDelimitedTokenTrees(ref trees) => write!(f , "[{}]" , trees . iter () . map (| t | t . to_string ()) . collect :: < Vec < String >  > () . join (" ")), & Token::ParensDelimitedTokenTrees(ref trees) => write!(f , "({})" , trees . iter () . map (| t | t . to_string ()) . collect :: < Vec < String >  > () . join (" ")), & Token::BracesDelimitedTokenTrees(ref trees) => write!(f , "{{{}}}" , trees . iter () . map (| t | t . to_string ()) . collect :: < Vec < String >  > () . join (" ")), & Token::LiteralIdent(ref string) => write!(f , "{}" , string), & Token::Dot => write!(f , "."), & Token::Comma => write!(f , ","), & Token::Semicolon => write!(f , ";"), & Token::ModSep => write!(f , "::"), & Token::Vertical => write!(f , "|"), & Token::Ampersand => write!(f , "&"), & Token::Plus => write!(f , "+"), & Token::Minus => write!(f , "-"), & Token::Star => write!(f , "*"), & Token::Slash => write!(f , "/"), & Token::Bang => write!(f , "!"), & Token::LT => write!(f , "<"), & Token::GT => write!(f , ">"), & Token::NE => write!(f , "!="), & Token::EqualEqual => write!(f , "=="), & Token::AndAnd => write!(f , "&&"), & Token::OrOr => write!(f , "||"), & Token::PlusEqual => write!(f , "+="), & Token::FatArrow => write!(f , "=>"), & Token::DotDot => write!(f , ".."), & Token::NoSpace => write!(f , ""), & Token::MatchClause(ref attributes,ref pattern,ref token) => write!(f , "{} => {}," , pattern , token), & Token::PatTup(ref patterns) => write!(f , "{}" , patterns . iter () . map (| p | p . to_string ()) . collect :: < Vec < String >  > () . join (" ")), & Token::LittleSelf => write!(f , "self"), _ => panic!("panic displaying {:?}" , self), }
}

}

#[derive(Debug)]
struct Rule{
patterns:Vec<PatKind>,
expression:Rc<Token>,
priority:Option<String>,
associativity:Option<Associativity>,
}

#[derive(Debug)]
struct TokenInfo{
id:String,
type_arguments:Vec<TyLf>,
is_terminal:bool,
keyword:Option<String>,
re:Option<String>,
fn_match:Option<ItemKind>,
rules:Vec<Rule>,
}

struct Compiler<'a>{
source:&'a Token,
token_info:Vec<TokenInfo>,
first_nonterminal:Option<usize>,
token_name_to_index:HashMap<String,usize>,
ordering:HashMap<(String,String),Ordering>,
ignore_res:Vec<(usize,String)>,
}

#[allow(unused)]
impl<'a> Compiler<'a> {
fn process_token(&mut self,token:& Token){
match token { & Token::WholeCrate(ref items) => {for item in items {self.process_token(item);}}, & Token::ModItem(ref attributes,ref item) => {match item { & ItemKind::Fixme => println!("fixme item={:?}" , item), & ItemKind::Macro(ref path,ref id,ref tree) => {match (path.as_ref(),tree.as_ref()) { (& Token::PathExpr(PathKind::Ident(ref s)),& Token::ParensDelimitedTokenTrees(ref data)) => {if s == "keyword_terminal" {let mut comma_index=0;
while (comma_index < (data.len())) && ((* data[comma_index]) != Token::Comma) {comma_index += 1;}
if comma_index < (data.len()) {match (data[0].as_ref(),data[comma_index + 1].as_ref()) { (& Token::LiteralIdent(ref id),& Token::LitStr(ref key)) => {let type_arguments=if let & Token::ParensDelimitedTokenTrees(ref data_types)=data[1].as_ref() {let mut new=vec![];
for dt in data_types {if let & Token::LiteralIdent(ref s)=dt.as_ref() {new.push(TyLf::Type(TyKind::Path(PathWKind::Ident(s.clone()))));} else {panic!("problem parsing types in macro {:?}" , item);}} new} else { vec![]};
if id == "_" {self.ignore_res.push((self.token_info.len(),key[1..(key.len() - 1)].to_string()));} else {self.token_info.push(TokenInfo{id:id.clone(),
type_arguments,
is_terminal:true,
keyword:Some(key[1..(key.len() - 1)].to_string()),
re:None,
fn_match:None,
rules:vec![],});}}, _ => println!("incorrect data in re_terminal"), }} else {println!("incorrect data in re_terminal");}}
if s == "re_terminal" {let mut comma_index=0;
while (comma_index < (data.len())) && ((* data[comma_index]) != Token::Comma) {comma_index += 1;}
if comma_index < (data.len()) {match (data[0].as_ref(),data[comma_index + 1].as_ref()) { (& Token::LiteralIdent(ref id),& Token::LitStr(ref re)) => {let type_arguments=if let & Token::ParensDelimitedTokenTrees(ref data_types)=data[1].as_ref() {let mut new=vec![];
for dt in data_types {if let & Token::LiteralIdent(ref s)=dt.as_ref() {new.push(TyLf::Type(TyKind::Path(PathWKind::Ident(s.clone()))));} else {panic!("problem parsing types in macro {:?}" , item);}} new} else { vec![]};
if id == "_" {self.ignore_res.push((self.token_info.len(),re[1..(re.len() - 1)].to_string()));} else {self.token_info.push(TokenInfo{id:id.clone(),
type_arguments,
is_terminal:true,
keyword:None,
re:Some(re[1..(re.len() - 1)].to_string()),
fn_match:None,
rules:vec![],});}}, _ => println!("incorrect data in re_terminal"), }} else {println!("incorrect data in re_terminal");}} else if s == "ordering" {let mut order=vec![];
for elem in data {match elem.as_ref() { & Token::LiteralIdent(ref id) => order.push(id.clone()), & Token::Comma => (), _ => panic!("incorrect token in ordering! {:?}" , elem), }
;}
for i in 0..(order.len()) {for j in 0..(order.len()) {self.ordering.insert((order[i].clone(),order[j].clone()),i.cmp(&j));}}}}, _ => println!("ignoring macro {:?}" , token), }
;}, & ItemKind::Terminal(ref id,ref ty,ref items) => {let type_arguments=match ty { & None => vec![], & Some(ref mts) => match mts.as_ref() { & Token::MaybeTySums(ref types) => types.clone(), _ => panic!(""), }, };
let mut fn_match=None;
for item in items {match item { & ItemKind::FN(ref name,ref lifetimes,ref _gp,ref _params,ref _oret,ref _bs,ref _be) => {if name == "_match" {fn_match = (Some(item.clone()));} else {panic!("received fn {} is terminal {}" , name , id);}}, _ => panic!("We do not know what to do with item {:?} in terminal {}" , item , id), }
;}
self.token_info.push(TokenInfo{id:id.clone(),
type_arguments,
is_terminal:true,
keyword:None,
re:None,
fn_match,
rules:vec![],});}, & ItemKind::Nonterminal(ref id,ref ty,ref clauses) => {if let None=self.first_nonterminal {self.first_nonterminal = (Some(self.token_info.len()));}
let mut rules=vec![];
for clause in clauses {if let & Token::MatchClause(ref attributes,ref patterns,ref expression)=clause.as_ref() {let mut rule_patterns=vec![];
if let & PatKind::Tuple(ref patterns)=patterns {rule_patterns = (patterns.clone());}
let mut priority=None;
let mut associativity=None;
for attr in attributes {if let & AttrKind::Sequence(ref attr_name,ref seq)=attr {if attr_name == "priority" {if seq.len() != 1 {panic!("there must be exactly one priority flag ({:?})" , attr);}
if let AttrKind::Flag(ref p_flag)=seq[0] {priority = (Some(p_flag.clone()));} else {panic!("I do not understand this priority {:?}" , attr);}} else if attr_name == "associativity" {if seq.len() != 1 {panic!("there must be exactly one associativity flag ({:?})" , attr);}
if let AttrKind::Flag(ref o_flag)=seq[0] {if o_flag == "left" {associativity = (Some(Associativity::Left));} else if o_flag == "right" {associativity = (Some(Associativity::Right));} else {panic!("Associativity must be left or right, no {:?}" , attr);}} else {panic!("I do not understand this associativity {:?}" , attr);}}}}
rules.push(Rule{patterns:rule_patterns,
expression:expression.clone(),
priority,
associativity,});}}
let type_arguments=match ty { & None => vec![], & Some(ref mts) => match mts.as_ref() { & Token::MaybeTySums(ref types) => types.clone(), _ => panic!(""), }, };
self.token_info.push(TokenInfo{id:id.clone(),
type_arguments,
is_terminal:false,
keyword:None,
re:None,
fn_match:None,
rules,});}, _ => {for attr in attributes {println!("{}" , attr);}
println!("{}" , item);}, }}, _ => (), }
;
}

fn compile(&mut self){
self.process_token(self.source);
for (i,token) in self.token_info.iter().enumerate() {self.token_name_to_index.insert(token.id.clone(),i + 1);}
println!("#[derive(Clone,Debug,PartialEq)]");
println!("enum Token{{DummyStart,");
for token in self.token_info.iter() {if token.type_arguments.len() > 0 {print!("{}({})," , token . id , token . type_arguments . iter () . map (| t | format ! ("{}" , t)) . collect :: < Vec < String >  > () . join (","));} else {print!("{}," , token . id);}}
println!("}}\nimpl Default for Token {{ fn default()->Self{{Token::DummyStart}} }}");
println!("struct ParsingTables {{ }}");
println!("impl ParsingTablesTrait<Token> for ParsingTables {{");
println!("fn initial()->usize {{ {} }}" , self . first_nonterminal . expect ("No non-terminal token has been found.") + 1);
println!("#[allow(unused)]\nfn match_some(parser: &mut Parser<Token,Self>) -> Option<(usize,Token)> {{ let source=parser.cursor;");
let mut ignore_it=self.ignore_res.iter();
let (mut ignore_pos,mut ignore_sre)=if let Some(& (pos,ref sre))=ignore_it.next() { (Some(pos),Some(sre.clone()))} else { (None,None)};
for (i,token) in self.token_info.iter().enumerate() {if ignore_pos == (Some(i)) {if let Some(sre)=ignore_sre {println!("match {{ match parser.re(\"{}\",source) {{ None => None, Some((size,_string)) => Some((size,())) }} }}" , sre);
println!("{{ None => (), Some((size,_result)) => return Some((size,Token::DummyStart)), }};");}
if let Some(& (pos,ref sre))=ignore_it.next() {ignore_pos = (Some(pos));
ignore_sre = (Some(sre.clone()));} else {ignore_pos = None;
ignore_sre = None;}
;}
if token.is_terminal {if let Some(ref key)=token.keyword {if token.type_arguments.len() == 0 {println!("match {{ match parser.keyword(\"{}\",source) {{ None => None, Some((size,_string)) => Some((size,())) }} }}" , key);
println!("{{ None => (), Some((size,_result)) => return Some((size,Token::{})), }};" , token . id);} else {println!("match {{ match parser.keyword(\"{}\",source) {{ None => None, Some((size,string)) => Some((size,string.parse::<{}>().unwrap() )) }} }}" , key , token . type_arguments . iter () . map (| t | t . to_string ()) . collect :: < Vec < String >  > () . join (","));
println!("{{ None => (), Some((size,result)) => return Some((size,Token::{}(result))), }};" , token . id);}} else if let Some(ref sre)=token.re {if token.type_arguments.len() == 0 {println!("match {{ match parser.re(\"{}\",source) {{ None => None, Some((size,_string)) => Some((size,())) }} }}" , sre);
println!("{{ None => (), Some((size,_result)) => return Some((size,Token::{})), }};" , token . id);} else {println!("match {{ match parser.re(\"{}\",source) {{ None => None, Some((size,string)) => Some((size,string.parse::<{}>().unwrap() )) }} }}" , sre , token . type_arguments . iter () . map (| t | t . to_string ()) . collect :: < Vec < String >  > () . join (","));
println!("{{ None => (), Some((size,result)) => return Some((size,Token::{}(result))), }};" , token . id);}} else if let Some(ref fun)=token.fn_match {println!("{{ {}" , fun);
if token.type_arguments.len() == 0 {println!("match _match(parser,source) {{ None=>(), Some((size,_result)) => return Some((size,Token::{})), }} }};" , token . id);} else {println!("match _match(parser,source) {{ None=>(), Some((size,result)) => return Some((size,Token::{}(result))), }} }};" , token . id);}} else {panic!("terminal token {} has not matching function" , token . id);}}}
println!("None }}//match_some");
println!("fn predict(parser:&mut Parser<Token,Self>,index:usize,state_index:usize,token:usize) {{ match token {{");
let mut irule=1;
for (i,token) in self.token_info.iter().enumerate() {if ! token.is_terminal {println!("{} => {{" , i + 1);
for rule in token.rules.iter() {println!("parser.sets[index].predict(State::new({rule},{left},vec![{right}],index,EarleyKind::Predict(state_index)));" , rule = irule , left = i + 1 , right = rule . patterns . iter () . map (| p | match p {& PatKind :: Path (ref path) => match path {& PathKind :: Ident (ref string) => self . token_name_to_index . get (string) . expect (& format ! ("string {} not found in map" , string)) . to_string () , _ => panic ! ("") ,} , & PatKind :: Enum (ref name , _) => match name . as_ref () {& Token :: PathExpr (PathKind :: Ident (ref string)) => self . token_name_to_index . get (string) . expect (& format ! ("string {} not found in map" , string)) . to_string () , _ => panic ! ("") ,} , & PatKind :: Identifier (_ , ref rc_pat) => match rc_pat . as_ref () {& PatKind :: Path (ref path) => match path {& PathKind :: Ident (ref string) => self . token_name_to_index . get (string) . expect (& format ! ("string {} not found in map" , string)) . to_string () , _ => panic ! ("") ,} , & PatKind :: Enum (ref name , _) => match name . as_ref () {& Token :: PathExpr (PathKind :: Ident (ref string)) => self . token_name_to_index . get (string) . expect (& format ! ("string {} not found in map" , string)) . to_string () , _ => panic ! ("") ,} , _ => panic ! ("") ,} , _ => panic ! ("received pattern {:?} in rule" , p) ,}) . collect :: < Vec < String >  > () . join (","));
irule += 1;}
println!("}}");}}
println!("_ => panic!(\"\"), }} }}//predict");
println!("#[allow(unused)]\nfn compute_value(state:&mut State<Token>) {{ state.computed_value = Some( match state.rule {{ 0 => state.values[0].clone(),");
let mut irule=1;
for token in self.token_info.iter() {for rule in token.rules.iter() {let n=token.type_arguments.len();
if rule.patterns.len() == 0 {if n == 0 {println!("{} => {{ {}; Token::{} }}," , irule , rule . expression , token . id);} else if n == 1 {println!("{} => Token::{}({})," , irule , token . id , rule . expression);} else {let v=(0..n).map(|i|format!("x{}" , i)).collect::<Vec<String>>().join(",");
println!("{} => {{ let ({})={}; Token::{}({}) }}," , irule , v , rule . expression , token . id , v);}} else {let pattern_string=rule.patterns.iter().map(|p|match p { & PatKind::Path(ref path) => match path { & PathKind::Ident(ref string) => {let index=self.token_name_to_index.get(string).expect(&format!("{} is not a token" , string));
let n=self.token_info[* index - 1].type_arguments.len();
if n == 0 { format!("Token::{}" , string)} else { format!("Token::{}({})" , string , (0 .. n) . map (| _ | String :: from ("_")) . collect :: < Vec < String >  > () . join (","))}}, _ => panic!(""), }, & PatKind::Enum(ref name,ref tuple) => match name.as_ref() { & Token::PathExpr(ref string) => format!("Token::{}({})" , string , tuple . iter () . map (| x | format ! ("{}" , x)) . collect :: < Vec < String >  > () . join (",")), _ => panic!("name={:?} tuple={:?}" , name , tuple), }, & PatKind::Identifier(ref bind_name,ref rc_pat) => match rc_pat.as_ref() { & PatKind::Path(ref path) => match path { & PathKind::Ident(ref string) => {let index=self.token_name_to_index.get(string).expect(&format!("{} is not a token" , string));
let n=self.token_info[* index - 1].type_arguments.len();
if n == 0 { format!("ref mut {} @ Token::{}" , bind_name , string)} else { format!("ref mut {} @ Token::{}({})" , bind_name , string , (0 .. n) . map (| _ | String :: from ("_")) . collect :: < Vec < String >  > () . join (","))}}, _ => panic!(""), }, & PatKind::Enum(ref name,ref tuple) => match name.as_ref() { & Token::PathExpr(ref string) => format!("ref mut {} @ Token::{}({})" , bind_name , string , tuple . iter () . map (| x | format ! ("{}" , x)) . collect :: < Vec < String >  > () . join (",")), _ => panic!("name={:?} tuple={:?}" , name , tuple), }, _ => panic!(""), }, _ => panic!("received {:?}" , p), }).collect::<Vec<String>>().join(",");
if rule.patterns.len() == 1 {println!("{} => match &mut state.values[0] {{" , irule);
print!("{}" , pattern_string);} else {println!("{} => match &mut state.values[0..{}] {{" , irule , rule . patterns . len ());
print!("&mut [{}]" , pattern_string);}
if n == 0 {println!(" => {{ {}; Token::{} }}," , rule . expression , token . id);} else if n == 1 {println!(" => Token::{}({})," , token . id , rule . expression);} else {let v=(0..n).map(|i|format!("x{}" , i)).collect::<Vec<String>>().join(",");
println!(" => {{ let ({})={}; Token::{}({}) }}," , v , rule . expression , token . id , v);}
println!("_ => panic!(\"\"), }},");}
irule += 1;}}
println!("_ => panic!(\"\"), }}) }}//compute_value");
println!("fn table_terminal(token_index:usize)->bool {{ match token_index {{");
println!("{} => true," , self . token_info . iter () . enumerate () . filter_map (| (i , t) | if t . is_terminal {Some ((i + 1) . to_string ())} else {None}) . collect :: < Vec < String >  > () . join ("|"));
println!("0|{} => false," , self . token_info . iter () . enumerate () . filter_map (| (i , t) | if ! t . is_terminal {Some ((i + 1) . to_string ())} else {None}) . collect :: < Vec < String >  > () . join ("|"));
println!("_ => panic!(\"table_terminal\"), }} }}//table_terminal");
println!("fn table_priority(a:usize, b:usize) -> Option<Ordering> {{ match (a,b) {{");
let mut irule=1;
for ltoken in self.token_info.iter() {for lrule in ltoken.rules.iter() {if let Some(ref lorder)=lrule.priority {let mut jrule=1;
for rtoken in self.token_info.iter() {for rrule in rtoken.rules.iter() {if let Some(ref rorder)=rrule.priority {println!("({},{}) => Some(Ordering::{:?})," , irule , jrule , self . ordering . get (& (lorder . clone () , rorder . clone ())) . expect ("what?"));}
jrule += 1;}}}
irule += 1;}}
println!("_ => None, }} }}//table_priority");
println!("fn table_associativity(rule:usize) -> Option<Associativity> {{ match rule {{");
let mut irule=1;
for token in self.token_info.iter() {for rule in token.rules.iter() {if let Some(ref a)=rule.associativity {match a { & Associativity::Left => println!("{} => Some(Associativity::Left)," , irule), & Associativity::Right => println!("{} => Some(Associativity::Right)," , irule), }
;}
irule += 1;}}
println!("_ => None, }} }}//table_associativity");
println!("fn to_usize(token:&Token) -> usize {{ match token {{ &Token::DummyStart => 0,");
for (i,token) in self.token_info.iter().enumerate() {if token.type_arguments.len() == 0 {println!("&Token::{} => {}," , token . id , i + 1);} else {println!("&Token::{}({}) => {}," , token . id , (0 .. token . type_arguments . len ()) . map (| _ | String :: from ("_")) . collect :: < Vec < String >  > () . join (",") , i + 1);}}
println!("}} }}//to_usize");
println!("}}//impl");
}

}

fn main(){
let args:Vec<String>=env::args().collect();
if args.len() != 2 {println!("Use:\n\t{} filename" , args [0]);
return;}
let mut f=File::open(&args[1]).expect("file cannot be opened");
let mut contents=String::new();
f.read_to_string(&mut contents).expect("something went wrong reading the file");
match Parser::<Token,ParsingTables>::parse(&contents,None,1) { Err(x) => println!("error parsing: {:?}" , x), Ok(x) => {let mut compiler=Compiler{source:&x,
token_info:vec![],
first_nonterminal:None,
token_name_to_index:HashMap::new(),
ordering:HashMap::new(),
ignore_res:vec![],};
compiler.compile();}, }
;
}

#[derive(Clone,Debug,PartialEq)]
#[allow(dead_code)]
enum Token{DummyStart,
Static,Mut,Const,Crate,Extern,As,Struct,Enum,Union,Mod,Unsafe,FN,Pub,LittleSelf,Type,For,Trait,DEFAULT,Impl,Where,Super,BOX,Ref,Typeof,StaticLifetime,Continue,Return,Break,Yield,Move,Match,If,Else,LiteralLet,While,Loop,In,True,False,Catch,Use,Terminal,Nonterminal,ShebangLine,LitInteger(usize),LitByte,LitChar(char),LiteralLifetime(String),LitFloat,LitStr(String),LitStrRaw,LitByteStr,LitByteStrRaw,NoSpace,InnerDocComment,OuterDocComment(String),LiteralIdent(String),Shebang,NumberSign,FatArrow,EqualEqual,NE,Equal,LArrow,RArrow,LE,GE,MinusEqual,AndEqual,OrEqual,PlusEqual,StarEqual,SlashEqual,CaretEqual,PercentEqual,GT,Underscore,OrOr,Vertical,Comma,AndAnd,Ampersand,DotDotDot,DotDot,Dot,ModSep,Colon,Caret,Percent,Semicolon,Bang,At,Star,QuestionMark,LBracket,RBracket,LPar,RPar,LBrace,RBrace,LT,Plus,Minus,Slash,WholeCrate(Vec<Rc<Token>>),MaybeShebang,MaybeInnerAttrs,InnerAttrs,InnerAttr,MaybeOuterAttrs(Vec<AttrKind>),OuterAttrs(Vec<AttrKind>),OuterAttr(AttrKind),MetaItem(AttrKind),MetaSeq(Vec<AttrKind>),MaybeModItems(Vec<Rc<Token>>),ModItems(Vec<Rc<Token>>),AttrsAndVis(Vec<AttrKind>),ModItem(Vec<AttrKind>,ItemKind),Item(ItemKind),StmtItem(ItemKind),ItemStatic,ItemConst,ItemMacro(ItemKind),ViewItem(ViewKind),ExternFnItem,UseItem(ViewKind),ViewPath(ViewKind),BlockItem(ItemKind),MaybeTyAscription(Option<TyLf>),MaybeInitExpr(Option<ExprKind>),ItemStruct(ItemKind),StructDeclArgs(Vec<(String,TyLf)>),StructTupleArgs,StructDeclFields(Vec<(String,TyLf)>),StructDeclField(String,TyLf),StructTupleFields,StructTupleField,ItemEnum(ItemKind),EnumDefs(Vec<(String,Vec<TyLf>)>),EnumDef(String,Vec<TyLf>),EnumArgs(Vec<TyLf>),ItemUnion,ItemMod,ItemForeignMod,MaybeAbi,MaybeForeignItems,ForeignItems,ForeignItem,ItemForeignStatic,ItemForeignFn,FnDeclAllowVariadic,FnParamsAllowVariadic,Visibility,IdentsOrSelf(Vec<String>),IdentOrSelf(String),ItemType,ForSized,ItemTrait,MaybeTraitItems,TraitItems,TraitItem,TraitConst,MaybeConstDefault,TraitType,MaybeUnsafe,MaybeDefaultMaybeUnsafe,TraitMethod,TypeMethod,Method,ImplMethod(ItemKind),ItemImpl(ItemKind),MaybeImplItems(Vec<ItemKind>),ImplItems(Vec<ItemKind>),ImplItem(ItemKind),MaybeDefault,ImplConst,ImplType,ItemFn(ItemKind),ItemUnsafeFn,FnDecl(Vec<(PatKind,TyLf)>,Option<TyKind>),FnDeclWithSelf(bool,bool,bool,Option<TyLf>,Vec<(PatKind,TyLf)>,Option<TyKind>),FnDeclWithSelfAllowAnonParams,FnParams(Vec<(PatKind,TyLf)>),FnAnonParams,FnParamsWithSelf(bool,bool,bool,Option<TyLf>,Vec<(PatKind,TyLf)>),FnAnonParamsWithSelf,MaybeParams(Vec<(PatKind,TyLf)>),Params(Vec<(PatKind,TyLf)>),Param(PatKind,TyLf),InferrableParams(Vec<(PatKind,Option<TyLf>)>),InferrableParam(PatKind,Option<TyLf>),MaybeCommaParams(Vec<(PatKind,TyLf)>),MaybeCommaAnonParams,MaybeAnonParams,AnonParams,AnonParam,AnonParamsAllowVariadicTail,NamedArg,RetTy(Option<TyKind>),GenericParams(Vec<String>,Vec<String>),MaybeWhereClause,WhereClause,WherePredicates,WherePredicate,MaybeForLifetimes,TyParams(Vec<String>),PathNoTypesAllowed(PathNKind),PathGenericArgsWithoutColons(PathWKind),GenericArgs(Vec<TyLf>),GenericValues(Vec<TyLf>),MaybeTySumsAndOrBindings(Vec<TyLf>),MaybeBindings,Pat(PatKind),PatsOr(PatKind),BindingMode(BindKind),LitOrPath(PathKind),PatField,PatFields,PatStruct,PatTup(Vec<PatKind>),PatTupElts(Vec<PatKind>),PatVec,PatVecElts,Ty(TyKind),TyPrim(TyKind),TyBareFn,TyFnDecl,TyClosure,ForInType,ForInTypeSuffix,MaybeMut(bool),MaybeMutOrConst,TyQualifiedPathAndGenericValues,TyQualifiedPath,MaybeTySums(Vec<TyLf>),TySums(Vec<TyLf>),TySum(TyLf),TySumElt(TyLf),TyPrimSum(TyLf),TyPrimSumElt(TyLf),MaybeTyParamBounds,TyParamBounds,Boundseq,Polybound,Bindings,Binding,TyParam(String),MaybeBounds,Bounds,Bound,MaybeLTBounds,LTBounds,MaybeTyDefault,MaybeLifetimes,Lifetimes(Vec<String>),LifetimeAndBounds(String),Lifetime(String),TraitRef(PathWKind),InnerAttrsAndBlock(Vec<StmtKind>,Option<ExprKind>),Block(Vec<StmtKind>,Option<ExprKind>),MaybeStmts(Vec<StmtKind>,Option<ExprKind>),Stmts(Vec<StmtKind>),Stmt(StmtKind),MaybeExprs(Vec<ExprKind>),MaybeExpr(Option<ExprKind>),Exprs(Vec<ExprKind>),PathExpr(PathKind),PathGenericArgsWithColons(PathKind),MacroExpr(Rc<Token>,Option<Rc<Token>>,Rc<Token>),NonblockExpr(ExprKind),Expr(ExprKind),ExprNostruct(ExprKind),NonblockPrefixExprNostruct(ExprKind),NonblockPrefixExpr(ExprKind),ExprQualifiedPath,MaybeQPathParams,MaybeAsTraitRef,LambdaExpr(ExprKind),LambdaExprNoFirstBar(ExprKind),LambdaExprNostruct(ExprKind),LambdaExprNostructNoFirstBar(ExprKind),VecExpr,StructExprFields(Vec<(String,Option<ExprKind>)>),MaybeFieldInits(Vec<(String,Option<ExprKind>)>),FieldInits(Vec<(String,Option<ExprKind>)>),FieldInit(String,Option<ExprKind>),DefaultFieldInit,BlockExpr(Rc<Token>),FullBlockExpr(Rc<Token>),BlockExprDot,ExprMatch(ExprKind,Vec<Rc<Token>>),MatchClauses(Vec<Rc<Token>>),MatchClause(Vec<AttrKind>,PatKind,Rc<Token>),NonblockMatchClause(Vec<AttrKind>,PatKind,Rc<Token>),BlockMatchClause(Vec<AttrKind>,PatKind,Rc<Token>),MaybeGuard,ExprIf(ExprKind,Rc<Token>,Option<Rc<Token>>),ExprIfLet(PatKind,ExprKind,Rc<Token>,Option<Rc<Token>>),BlockOrIf(Rc<Token>),ExprWhile(ExprKind,Rc<Token>),ExprWhileLet,ExprLoop(Rc<Token>),ExprFor(PatKind,ExprKind,Rc<Token>),MaybeLabel,Let(StmtKind),Lit(Rc<Token>),Str(String),MaybeIdent,Ident(String),UnpairedToken(Rc<Token>),TokenTrees(Vec<Rc<Token>>),TokenTree(Rc<Token>),DelimitedTokenTrees(Rc<Token>),ParensDelimitedTokenTrees(Vec<Rc<Token>>),BracesDelimitedTokenTrees(Vec<Rc<Token>>),BracketsDelimitedTokenTrees(Vec<Rc<Token>>),MaybeSpace,ItemTerminal(ItemKind),MaybeTerminalItems(Vec<ItemKind>),TerminalItems(Vec<ItemKind>),TerminalItem(ItemKind),ItemNonterminal(ItemKind),}
impl Default for Token { fn default()->Self{Token::DummyStart} }
struct ParsingTables { }
impl ParsingTablesTrait<Token> for ParsingTables {
fn initial()->usize { 105 }
#[allow(unused)]
fn match_some(parser: &mut Parser<Token,Self>) -> Option<(usize,Token)> { let source=parser.cursor;
match { match parser.keyword("static",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Static)), };
match { match parser.keyword("mut",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Mut)), };
match { match parser.keyword("const",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Const)), };
match { match parser.keyword("crate",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Crate)), };
match { match parser.keyword("extern",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Extern)), };
match { match parser.keyword("as",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::As)), };
match { match parser.keyword("struct",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Struct)), };
match { match parser.keyword("enum",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Enum)), };
match { match parser.keyword("union",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Union)), };
match { match parser.keyword("mod",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Mod)), };
match { match parser.keyword("unsafe",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Unsafe)), };
match { match parser.keyword("fn",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::FN)), };
match { match parser.keyword("pub",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Pub)), };
match { match parser.keyword("self",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::LittleSelf)), };
match { match parser.keyword("type",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Type)), };
match { match parser.keyword("for",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::For)), };
match { match parser.keyword("trait",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Trait)), };
match { match parser.keyword("default",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::DEFAULT)), };
match { match parser.keyword("impl",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Impl)), };
match { match parser.keyword("where",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Where)), };
match { match parser.keyword("super",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Super)), };
match { match parser.keyword("box",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::BOX)), };
match { match parser.keyword("ref",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Ref)), };
match { match parser.keyword("typeof",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Typeof)), };
match { match parser.keyword("'static",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::StaticLifetime)), };
match { match parser.keyword("continue",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Continue)), };
match { match parser.keyword("return",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Return)), };
match { match parser.keyword("break",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Break)), };
match { match parser.keyword("yield",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Yield)), };
match { match parser.keyword("move",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Move)), };
match { match parser.keyword("match",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Match)), };
match { match parser.keyword("if",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::If)), };
match { match parser.keyword("else",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Else)), };
match { match parser.keyword("let",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::LiteralLet)), };
match { match parser.keyword("while",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::While)), };
match { match parser.keyword("loop",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Loop)), };
match { match parser.keyword("in",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::In)), };
match { match parser.keyword("true",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::True)), };
match { match parser.keyword("false",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::False)), };
match { match parser.keyword("catch",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Catch)), };
match { match parser.keyword("use",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Use)), };
match { match parser.keyword("terminal",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Terminal)), };
match { match parser.keyword("nonterminal",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Nonterminal)), };
{ fn _match(parser:&mut Parser<Token,ParsingTables>,source:& str)->Option<(usize,())>{
None}

match _match(parser,source) { None=>(), Some((size,_result)) => return Some((size,Token::ShebangLine)), } };
match { match parser.re("[0-9]+",source) { None => None, Some((size,string)) => Some((size,string.parse::<usize>().unwrap() )) } }
{ None => (), Some((size,result)) => return Some((size,Token::LitInteger(result))), };
{ fn _match(parser:&mut Parser<Token,ParsingTables>,source:& str)->Option<(usize,())>{
None}

match _match(parser,source) { None=>(), Some((size,_result)) => return Some((size,Token::LitByte)), } };
{ fn _match(parser:&mut Parser<Token,ParsingTables>,source:& str)->Option<(usize,char)>{
let mut characters=source.chars();
if (characters.next()) == (Some('\'')) {let mut c=characters.next().unwrap();
let mut size=3;
if c == '\\' {c = (characters.next().unwrap());
size = 4;}
if characters.next().unwrap() == '\'' { Some((size,c))} else { None}} else { None}
}

match _match(parser,source) { None=>(), Some((size,result)) => return Some((size,Token::LitChar(result))), } };
match { match parser.re("'[a-zA-Z_]",source) { None => None, Some((size,string)) => Some((size,string.parse::<String>().unwrap() )) } }
{ None => (), Some((size,result)) => return Some((size,Token::LiteralLifetime(result))), };
{ fn _match(parser:&mut Parser<Token,ParsingTables>,source:& str)->Option<(usize,())>{
None}

match _match(parser,source) { None=>(), Some((size,_result)) => return Some((size,Token::LitFloat)), } };
{ fn _match(parser:&mut Parser<Token,ParsingTables>,source:& str)->Option<(usize,String)>{
let mut ret=None;
let mut characters=source.chars();
if (characters.next()) != (Some('"')) {} else {let mut size=1;
let mut r=String::from("\"");
loop {match characters.next() { None => break, Some('"') => {ret = (Some((size + 1,r + &"\"")));
break;}, Some('\\') => {match characters.next() { None => break, Some(c) => {r.push('\\');
r.push(c);}, }
;
size += 2;}, Some(c) => {r.push(c);
size += 1;}, }
;}}
ret}

match _match(parser,source) { None=>(), Some((size,result)) => return Some((size,Token::LitStr(result))), } };
{ fn _match(parser:&mut Parser<Token,ParsingTables>,source:& str)->Option<(usize,())>{
None}

match _match(parser,source) { None=>(), Some((size,_result)) => return Some((size,Token::LitStrRaw)), } };
{ fn _match(parser:&mut Parser<Token,ParsingTables>,source:& str)->Option<(usize,())>{
None}

match _match(parser,source) { None=>(), Some((size,_result)) => return Some((size,Token::LitByteStr)), } };
{ fn _match(parser:&mut Parser<Token,ParsingTables>,source:& str)->Option<(usize,())>{
None}

match _match(parser,source) { None=>(), Some((size,_result)) => return Some((size,Token::LitByteStrRaw)), } };
{ fn _match(parser:&mut Parser<Token,ParsingTables>,source:& str)->Option<(usize,())>{
None}

match _match(parser,source) { None=>(), Some((size,_result)) => return Some((size,Token::NoSpace)), } };
match { match parser.re("//![^\n]*\n",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::InnerDocComment)), };
match { match parser.re("///[^\n]*\n",source) { None => None, Some((size,string)) => Some((size,string.parse::<String>().unwrap() )) } }
{ None => (), Some((size,result)) => return Some((size,Token::OuterDocComment(result))), };
match { match parser.re("[a-zA-Z\\x80-\\xff_][a-zA-Z0-9\\x80-\\xff_]*",source) { None => None, Some((size,string)) => Some((size,string.parse::<String>().unwrap() )) } }
{ None => (), Some((size,result)) => return Some((size,Token::LiteralIdent(result))), };
match { match parser.re("#!",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Shebang)), };
match { match parser.re("#",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::NumberSign)), };
match { match parser.re("=>",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::FatArrow)), };
match { match parser.re("==",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::EqualEqual)), };
match { match parser.re("!=",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::NE)), };
match { match parser.re("=",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Equal)), };
match { match parser.re("<-",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::LArrow)), };
match { match parser.re("->",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::RArrow)), };
match { match parser.re("<=",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::LE)), };
match { match parser.re(">=",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::GE)), };
match { match parser.re("-=",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::MinusEqual)), };
match { match parser.re("&=",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::AndEqual)), };
match { match parser.re("\\|=",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::OrEqual)), };
match { match parser.re("\\+=",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::PlusEqual)), };
match { match parser.re("\\*=",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::StarEqual)), };
match { match parser.re("/=",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::SlashEqual)), };
match { match parser.re("\\^=",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::CaretEqual)), };
match { match parser.re("%=",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::PercentEqual)), };
{ fn _match(parser:&mut Parser<Token,ParsingTables>,source:& str)->Option<(usize,())>{
let mut it=source.chars();
match it.next() { Some('>') => match it.next() { Some('>') => {parser.tokens.push(Token::GT);
parser.tokens_range.push((parser.source_index,parser.source_index + 1));
parser.tokens.push(Token::NoSpace);
parser.tokens_range.push((parser.source_index,parser.source_index + 1)); Some((2,()))}, _ => Some((1,())), }, _ => None, }
}

match _match(parser,source) { None=>(), Some((size,_result)) => return Some((size,Token::GT)), } };
match { match parser.re("_",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Underscore)), };
match { match parser.re("\\|\\|",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::OrOr)), };
match { match parser.re("\\|",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Vertical)), };
match { match parser.re(",",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Comma)), };
match { match parser.re("&&",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::AndAnd)), };
match { match parser.re("&",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Ampersand)), };
match { match parser.re("\\.\\.\\.",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::DotDotDot)), };
match { match parser.re("\\.\\.",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::DotDot)), };
match { match parser.re("\\.",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Dot)), };
match { match parser.re("::",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::ModSep)), };
match { match parser.re(":",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Colon)), };
match { match parser.re("\\^",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Caret)), };
match { match parser.re("%",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Percent)), };
match { match parser.re(";",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Semicolon)), };
match { match parser.re("!",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Bang)), };
match { match parser.re("@",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::At)), };
match { match parser.re("\\*",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Star)), };
match { match parser.re("\\?",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::QuestionMark)), };
match { match parser.re("\\[",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::LBracket)), };
match { match parser.re("\\]",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::RBracket)), };
match { match parser.re("\\(",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::LPar)), };
match { match parser.re("\\)",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::RPar)), };
match { match parser.re("\\{",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::LBrace)), };
match { match parser.re("\\}",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::RBrace)), };
match { match parser.re("<",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::LT)), };
match { match parser.re("\\+",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Plus)), };
match { match parser.re("-",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Minus)), };
match { match parser.re("\\s+|\n|//[^\n]*\n|/\\*([^*]|\\*+[^/])*\\*+/",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::DummyStart)), };
match { match parser.re("/",source) { None => None, Some((size,_string)) => Some((size,())) } }
{ None => (), Some((size,_result)) => return Some((size,Token::Slash)), };
None }//match_some
fn predict(parser:&mut Parser<Token,Self>,index:usize,state_index:usize,token:usize) { match token {
105 => {
parser.sets[index].predict(State::new(1,105,vec![106,108,115],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(2,105,vec![106,115],index,EarleyKind::Predict(state_index)));
}
106 => {
parser.sets[index].predict(State::new(3,106,vec![44],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(4,106,vec![],index,EarleyKind::Predict(state_index)));
}
107 => {
parser.sets[index].predict(State::new(5,107,vec![108],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(6,107,vec![],index,EarleyKind::Predict(state_index)));
}
108 => {
parser.sets[index].predict(State::new(7,108,vec![109],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(8,108,vec![108,109],index,EarleyKind::Predict(state_index)));
}
109 => {
parser.sets[index].predict(State::new(9,109,vec![58,95,113,96],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(10,109,vec![55],index,EarleyKind::Predict(state_index)));
}
110 => {
parser.sets[index].predict(State::new(11,110,vec![111],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(12,110,vec![],index,EarleyKind::Predict(state_index)));
}
111 => {
parser.sets[index].predict(State::new(13,111,vec![112],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(14,111,vec![111,112],index,EarleyKind::Predict(state_index)));
}
112 => {
parser.sets[index].predict(State::new(15,112,vec![59,95,113,96],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(16,112,vec![56],index,EarleyKind::Predict(state_index)));
}
113 => {
parser.sets[index].predict(State::new(17,113,vec![309],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(18,113,vec![309,63,306],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(19,113,vec![309,97,114,98],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(20,113,vec![309,97,114,80,98],index,EarleyKind::Predict(state_index)));
}
114 => {
parser.sets[index].predict(State::new(21,114,vec![],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(22,114,vec![113],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(23,114,vec![114,80,113],index,EarleyKind::Predict(state_index)));
}
115 => {
parser.sets[index].predict(State::new(24,115,vec![116],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(25,115,vec![],index,EarleyKind::Predict(state_index)));
}
116 => {
parser.sets[index].predict(State::new(26,116,vec![118],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(27,116,vec![116,118],index,EarleyKind::Predict(state_index)));
}
117 => {
parser.sets[index].predict(State::new(28,117,vec![110,153],index,EarleyKind::Predict(state_index)));
}
118 => {
parser.sets[index].predict(State::new(29,118,vec![117,119],index,EarleyKind::Predict(state_index)));
}
119 => {
parser.sets[index].predict(State::new(30,119,vec![120],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(31,119,vec![123],index,EarleyKind::Predict(state_index)));
}
120 => {
parser.sets[index].predict(State::new(32,120,vec![121],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(33,120,vec![122],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(34,120,vec![156],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(35,120,vec![128],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(36,120,vec![124],index,EarleyKind::Predict(state_index)));
}
121 => {
parser.sets[index].predict(State::new(37,121,vec![1,309,87,224,63,271,90],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(38,121,vec![1,2,309,87,224,63,271,90],index,EarleyKind::Predict(state_index)));
}
122 => {
parser.sets[index].predict(State::new(39,122,vec![3,309,87,224,63,90],index,EarleyKind::Predict(state_index)));
}
123 => {
parser.sets[index].predict(State::new(40,123,vec![267,91,308,314,90],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(41,123,vec![267,91,308,315],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(42,123,vec![267,91,308,316,90],index,EarleyKind::Predict(state_index)));
}
124 => {
parser.sets[index].predict(State::new(43,124,vec![126],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(44,124,vec![125],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(45,124,vec![5,4,309,90],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(46,124,vec![5,4,309,6,309,90],index,EarleyKind::Predict(state_index)));
}
125 => {
parser.sets[index].predict(State::new(47,125,vec![5,145,178],index,EarleyKind::Predict(state_index)));
}
126 => {
parser.sets[index].predict(State::new(48,126,vec![41,127,90],index,EarleyKind::Predict(state_index)));
}
127 => {
parser.sets[index].predict(State::new(49,127,vec![207],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(50,127,vec![207,86,99,100],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(51,127,vec![86,99,100],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(52,127,vec![207,86,99,154,100],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(53,127,vec![86,99,154,100],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(54,127,vec![207,86,99,154,80,100],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(55,127,vec![86,99,154,80,100],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(56,127,vec![207,86,93],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(57,127,vec![86,93],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(58,127,vec![93],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(59,127,vec![99,100],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(60,127,vec![99,154,100],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(61,127,vec![99,154,80,100],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(62,127,vec![207,6,309],index,EarleyKind::Predict(state_index)));
}
128 => {
parser.sets[index].predict(State::new(63,128,vec![178],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(64,128,vec![179],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(65,128,vec![143],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(66,128,vec![144],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(67,128,vec![131],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(68,128,vec![138],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(69,128,vec![142],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(70,128,vec![158],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(71,128,vec![171],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(72,128,vec![318],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(73,128,vec![322],index,EarleyKind::Predict(state_index)));
}
129 => {
parser.sets[index].predict(State::new(74,129,vec![87,237],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(75,129,vec![],index,EarleyKind::Predict(state_index)));
}
130 => {
parser.sets[index].predict(State::new(76,130,vec![63,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(77,130,vec![],index,EarleyKind::Predict(state_index)));
}
131 => {
parser.sets[index].predict(State::new(78,131,vec![7,309,200,201,132],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(79,131,vec![7,309,200,133,201,90],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(80,131,vec![7,309,200,201,90],index,EarleyKind::Predict(state_index)));
}
132 => {
parser.sets[index].predict(State::new(81,132,vec![99,134,100],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(82,132,vec![99,134,80,100],index,EarleyKind::Predict(state_index)));
}
133 => {
parser.sets[index].predict(State::new(83,133,vec![97,136,98],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(84,133,vec![97,136,98,80],index,EarleyKind::Predict(state_index)));
}
134 => {
parser.sets[index].predict(State::new(85,134,vec![135],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(86,134,vec![134,80,135],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(87,134,vec![],index,EarleyKind::Predict(state_index)));
}
135 => {
parser.sets[index].predict(State::new(88,135,vec![117,309,87,237],index,EarleyKind::Predict(state_index)));
}
136 => {
parser.sets[index].predict(State::new(89,136,vec![137],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(90,136,vec![136,80,137],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(91,136,vec![],index,EarleyKind::Predict(state_index)));
}
137 => {
parser.sets[index].predict(State::new(92,137,vec![117,237],index,EarleyKind::Predict(state_index)));
}
138 => {
parser.sets[index].predict(State::new(93,138,vec![8,309,200,201,99,139,100],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(94,138,vec![8,309,200,201,99,139,80,100],index,EarleyKind::Predict(state_index)));
}
139 => {
parser.sets[index].predict(State::new(95,139,vec![140],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(96,139,vec![139,80,140],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(97,139,vec![],index,EarleyKind::Predict(state_index)));
}
140 => {
parser.sets[index].predict(State::new(98,140,vec![117,309,141],index,EarleyKind::Predict(state_index)));
}
141 => {
parser.sets[index].predict(State::new(99,141,vec![99,134,100],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(100,141,vec![99,134,80,100],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(101,141,vec![97,235,98],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(102,141,vec![63,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(103,141,vec![],index,EarleyKind::Predict(state_index)));
}
142 => {
parser.sets[index].predict(State::new(104,142,vec![9,309,200,201,99,134,100],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(105,142,vec![9,309,200,201,99,134,80,100],index,EarleyKind::Predict(state_index)));
}
143 => {
parser.sets[index].predict(State::new(106,143,vec![10,309,90],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(107,143,vec![10,309,99,115,100],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(108,143,vec![10,309,99,108,115,100],index,EarleyKind::Predict(state_index)));
}
144 => {
parser.sets[index].predict(State::new(109,144,vec![5,145,99,146,100],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(110,144,vec![5,145,99,108,146,100],index,EarleyKind::Predict(state_index)));
}
145 => {
parser.sets[index].predict(State::new(111,145,vec![307],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(112,145,vec![],index,EarleyKind::Predict(state_index)));
}
146 => {
parser.sets[index].predict(State::new(113,146,vec![147],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(114,146,vec![],index,EarleyKind::Predict(state_index)));
}
147 => {
parser.sets[index].predict(State::new(115,147,vec![148],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(116,147,vec![147,148],index,EarleyKind::Predict(state_index)));
}
148 => {
parser.sets[index].predict(State::new(117,148,vec![117,1,149],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(118,148,vec![117,150],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(119,148,vec![117,11,150],index,EarleyKind::Predict(state_index)));
}
149 => {
parser.sets[index].predict(State::new(120,149,vec![231,309,87,224,90],index,EarleyKind::Predict(state_index)));
}
150 => {
parser.sets[index].predict(State::new(121,150,vec![12,309,200,151,201,90],index,EarleyKind::Predict(state_index)));
}
151 => {
parser.sets[index].predict(State::new(122,151,vec![152,199],index,EarleyKind::Predict(state_index)));
}
152 => {
parser.sets[index].predict(State::new(123,152,vec![97,98],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(124,152,vec![97,188,98],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(125,152,vec![97,188,80,98],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(126,152,vec![97,188,80,83,98],index,EarleyKind::Predict(state_index)));
}
153 => {
parser.sets[index].predict(State::new(127,153,vec![13],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(128,153,vec![],index,EarleyKind::Predict(state_index)));
}
154 => {
parser.sets[index].predict(State::new(129,154,vec![155],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(130,154,vec![154,6,309],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(131,154,vec![154,80,155],index,EarleyKind::Predict(state_index)));
}
155 => {
parser.sets[index].predict(State::new(132,155,vec![309],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(133,155,vec![14],index,EarleyKind::Predict(state_index)));
}
156 => {
parser.sets[index].predict(State::new(134,156,vec![15,309,200,201,63,237,90],index,EarleyKind::Predict(state_index)));
}
157 => {
parser.sets[index].predict(State::new(135,157,vec![16,94,309],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(136,157,vec![16,309,94],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(137,157,vec![],index,EarleyKind::Predict(state_index)));
}
158 => {
parser.sets[index].predict(State::new(138,158,vec![165,17,309,200,157,241,201,99,159,100],index,EarleyKind::Predict(state_index)));
}
159 => {
parser.sets[index].predict(State::new(139,159,vec![160],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(140,159,vec![],index,EarleyKind::Predict(state_index)));
}
160 => {
parser.sets[index].predict(State::new(141,160,vec![161],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(142,160,vec![160,161],index,EarleyKind::Predict(state_index)));
}
161 => {
parser.sets[index].predict(State::new(143,161,vec![162],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(144,161,vec![164],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(145,161,vec![167],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(146,161,vec![110,123],index,EarleyKind::Predict(state_index)));
}
162 => {
parser.sets[index].predict(State::new(147,162,vec![110,3,309,129,163,90],index,EarleyKind::Predict(state_index)));
}
163 => {
parser.sets[index].predict(State::new(148,163,vec![63,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(149,163,vec![],index,EarleyKind::Predict(state_index)));
}
164 => {
parser.sets[index].predict(State::new(150,164,vec![110,15,247,90],index,EarleyKind::Predict(state_index)));
}
165 => {
parser.sets[index].predict(State::new(151,165,vec![11],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(152,165,vec![],index,EarleyKind::Predict(state_index)));
}
166 => {
parser.sets[index].predict(State::new(153,166,vec![18,11],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(154,166,vec![11],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(155,166,vec![11],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(156,166,vec![],index,EarleyKind::Predict(state_index)));
}
167 => {
parser.sets[index].predict(State::new(157,167,vec![168],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(158,167,vec![169],index,EarleyKind::Predict(state_index)));
}
168 => {
parser.sets[index].predict(State::new(159,168,vec![110,165,12,309,200,182,201,90],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(160,168,vec![110,3,165,12,309,200,182,201,90],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(161,168,vec![110,165,5,145,12,309,200,182,201,90],index,EarleyKind::Predict(state_index)));
}
169 => {
parser.sets[index].predict(State::new(162,169,vec![110,165,12,309,200,182,201,259],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(163,169,vec![110,3,165,12,309,200,182,201,259],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(164,169,vec![110,165,5,145,12,309,200,182,201,259],index,EarleyKind::Predict(state_index)));
}
170 => {
parser.sets[index].predict(State::new(165,170,vec![117,175,165,12,309,200,181,201,259],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(166,170,vec![117,175,3,165,12,309,200,181,201,259],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(167,170,vec![117,175,165,5,145,12,309,200,181,201,259],index,EarleyKind::Predict(state_index)));
}
171 => {
parser.sets[index].predict(State::new(168,171,vec![166,19,200,239,201,99,107,172,100],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(169,171,vec![166,19,200,97,224,98,201,99,107,172,100],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(170,171,vec![166,19,200,258,16,237,201,99,107,172,100],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(171,171,vec![166,19,200,91,258,16,237,201,99,107,172,100],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(172,171,vec![166,19,200,258,16,84,99,100],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(173,171,vec![166,19,200,91,258,16,84,99,100],index,EarleyKind::Predict(state_index)));
}
172 => {
parser.sets[index].predict(State::new(174,172,vec![173],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(175,172,vec![],index,EarleyKind::Predict(state_index)));
}
173 => {
parser.sets[index].predict(State::new(176,173,vec![174],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(177,173,vec![174,173],index,EarleyKind::Predict(state_index)));
}
174 => {
parser.sets[index].predict(State::new(178,174,vec![170],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(179,174,vec![117,123],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(180,174,vec![176],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(181,174,vec![177],index,EarleyKind::Predict(state_index)));
}
175 => {
parser.sets[index].predict(State::new(182,175,vec![18],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(183,175,vec![],index,EarleyKind::Predict(state_index)));
}
176 => {
parser.sets[index].predict(State::new(184,176,vec![117,175,122],index,EarleyKind::Predict(state_index)));
}
177 => {
parser.sets[index].predict(State::new(185,177,vec![117,175,15,309,200,63,237,90],index,EarleyKind::Predict(state_index)));
}
178 => {
parser.sets[index].predict(State::new(186,178,vec![12,309,200,180,201,259],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(187,178,vec![3,12,309,200,180,201,259],index,EarleyKind::Predict(state_index)));
}
179 => {
parser.sets[index].predict(State::new(188,179,vec![11,12,309,200,180,201,259],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(189,179,vec![3,11,12,309,200,180,201,259],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(190,179,vec![11,5,145,12,309,200,180,201,259],index,EarleyKind::Predict(state_index)));
}
180 => {
parser.sets[index].predict(State::new(191,180,vec![183,199],index,EarleyKind::Predict(state_index)));
}
181 => {
parser.sets[index].predict(State::new(192,181,vec![185,199],index,EarleyKind::Predict(state_index)));
}
182 => {
parser.sets[index].predict(State::new(193,182,vec![186,199],index,EarleyKind::Predict(state_index)));
}
183 => {
parser.sets[index].predict(State::new(194,183,vec![97,187,98],index,EarleyKind::Predict(state_index)));
}
184 => {
parser.sets[index].predict(State::new(195,184,vec![97,196,197,98],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(196,184,vec![97,98],index,EarleyKind::Predict(state_index)));
}
185 => {
parser.sets[index].predict(State::new(197,185,vec![97,231,14,129,192,98],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(198,185,vec![97,82,231,14,129,192,98],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(199,185,vec![97,82,257,231,14,129,192,98],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(200,185,vec![97,187,98],index,EarleyKind::Predict(state_index)));
}
186 => {
parser.sets[index].predict(State::new(201,186,vec![97,231,14,129,193,98],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(202,186,vec![97,82,231,14,129,193,98],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(203,186,vec![97,82,257,231,14,129,193,98],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(204,186,vec![97,194,98],index,EarleyKind::Predict(state_index)));
}
187 => {
parser.sets[index].predict(State::new(205,187,vec![188],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(206,187,vec![188,80],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(207,187,vec![],index,EarleyKind::Predict(state_index)));
}
188 => {
parser.sets[index].predict(State::new(208,188,vec![189],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(209,188,vec![188,80,189],index,EarleyKind::Predict(state_index)));
}
189 => {
parser.sets[index].predict(State::new(210,189,vec![213,87,237],index,EarleyKind::Predict(state_index)));
}
190 => {
parser.sets[index].predict(State::new(211,190,vec![191],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(212,190,vec![190,80,191],index,EarleyKind::Predict(state_index)));
}
191 => {
parser.sets[index].predict(State::new(213,191,vec![213,129],index,EarleyKind::Predict(state_index)));
}
192 => {
parser.sets[index].predict(State::new(214,192,vec![80],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(215,192,vec![80,188],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(216,192,vec![80,188,80],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(217,192,vec![],index,EarleyKind::Predict(state_index)));
}
193 => {
parser.sets[index].predict(State::new(218,193,vec![80],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(219,193,vec![80,195],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(220,193,vec![80,195,80],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(221,193,vec![],index,EarleyKind::Predict(state_index)));
}
194 => {
parser.sets[index].predict(State::new(222,194,vec![195],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(223,194,vec![195,80],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(224,194,vec![],index,EarleyKind::Predict(state_index)));
}
195 => {
parser.sets[index].predict(State::new(225,195,vec![196],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(226,195,vec![195,80,196],index,EarleyKind::Predict(state_index)));
}
196 => {
parser.sets[index].predict(State::new(227,196,vec![198,87,224],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(228,196,vec![224],index,EarleyKind::Predict(state_index)));
}
197 => {
parser.sets[index].predict(State::new(229,197,vec![80,83],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(230,197,vec![80,196,197],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(231,197,vec![],index,EarleyKind::Predict(state_index)));
}
198 => {
parser.sets[index].predict(State::new(232,198,vec![309],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(233,198,vec![77],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(234,198,vec![82,309],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(235,198,vec![82,77],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(236,198,vec![81,309],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(237,198,vec![81,77],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(238,198,vec![2,309],index,EarleyKind::Predict(state_index)));
}
199 => {
parser.sets[index].predict(State::new(239,199,vec![65,91],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(240,199,vec![65,224],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(241,199,vec![],index,EarleyKind::Predict(state_index)));
}
200 => {
parser.sets[index].predict(State::new(242,200,vec![101,76,317],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(243,200,vec![101,255,76,317],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(244,200,vec![101,255,80,76,317],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(245,200,vec![101,255,80,206,76,317],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(246,200,vec![101,255,80,206,80,76,317],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(247,200,vec![101,206,76,317],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(248,200,vec![101,206,80,76,317],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(249,200,vec![],index,EarleyKind::Predict(state_index)));
}
201 => {
parser.sets[index].predict(State::new(250,201,vec![],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(251,201,vec![202],index,EarleyKind::Predict(state_index)));
}
202 => {
parser.sets[index].predict(State::new(252,202,vec![20,203],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(253,202,vec![20,203,80],index,EarleyKind::Predict(state_index)));
}
203 => {
parser.sets[index].predict(State::new(254,203,vec![204],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(255,203,vec![203,80,204],index,EarleyKind::Predict(state_index)));
}
204 => {
parser.sets[index].predict(State::new(256,204,vec![205,257,87,249],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(257,204,vec![205,224,87,242],index,EarleyKind::Predict(state_index)));
}
205 => {
parser.sets[index].predict(State::new(258,205,vec![16,101,255,76],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(259,205,vec![],index,EarleyKind::Predict(state_index)));
}
206 => {
parser.sets[index].predict(State::new(260,206,vec![247],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(261,206,vec![206,80,247],index,EarleyKind::Predict(state_index)));
}
207 => {
parser.sets[index].predict(State::new(262,207,vec![309],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(263,207,vec![86,309],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(264,207,vec![14],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(265,207,vec![86,14],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(266,207,vec![21],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(267,207,vec![86,21],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(268,207,vec![207,86,309],index,EarleyKind::Predict(state_index)));
}
208 => {
parser.sets[index].predict(State::new(269,208,vec![309],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(270,208,vec![309,209],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(271,208,vec![309,97,235,98,199],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(272,208,vec![208,86,309],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(273,208,vec![208,86,309,209],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(274,208,vec![208,86,309,97,235,98,199],index,EarleyKind::Predict(state_index)));
}
209 => {
parser.sets[index].predict(State::new(275,209,vec![101,317,210,76,317],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(276,209,vec![101,317,210,67,317],index,EarleyKind::Predict(state_index)));
}
210 => {
parser.sets[index].predict(State::new(277,210,vec![211],index,EarleyKind::Predict(state_index)));
}
211 => {
parser.sets[index].predict(State::new(278,211,vec![236],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(279,211,vec![236,80],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(280,211,vec![236,80,245],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(281,211,vec![245],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(282,211,vec![245,80],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(283,211,vec![],index,EarleyKind::Predict(state_index)));
}
212 => {
parser.sets[index].predict(State::new(284,212,vec![80,245],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(285,212,vec![],index,EarleyKind::Predict(state_index)));
}
213 => {
parser.sets[index].predict(State::new(286,213,vec![77],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(287,213,vec![82,213],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(288,213,vec![82,2,213],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(289,213,vec![81,2,213],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(290,213,vec![97,98],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(291,213,vec![97,220,98],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(292,213,vec![95,222,96],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(293,213,vec![216],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(294,213,vec![216,83,216],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(295,213,vec![267,99,219,100],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(296,213,vec![267,97,98],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(297,213,vec![267,97,220,98],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(298,213,vec![267,91,308,313],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(299,213,vec![215,309],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(300,213,vec![309,92,213],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(301,213,vec![215,309,92,213],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(302,213,vec![22,213],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(303,213,vec![101,237,277,76,86,309],index,EarleyKind::Predict(state_index)));
}
214 => {
parser.sets[index].predict(State::new(304,214,vec![213],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(305,214,vec![214,79,213],index,EarleyKind::Predict(state_index)));
}
215 => {
parser.sets[index].predict(State::new(306,215,vec![23],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(307,215,vec![23,2],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(308,215,vec![2],index,EarleyKind::Predict(state_index)));
}
216 => {
parser.sets[index].predict(State::new(309,216,vec![267],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(310,216,vec![306],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(311,216,vec![103,306],index,EarleyKind::Predict(state_index)));
}
217 => {
parser.sets[index].predict(State::new(312,217,vec![309],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(313,217,vec![215,309],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(314,217,vec![22,309],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(315,217,vec![22,215,309],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(316,217,vec![309,87,213],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(317,217,vec![215,309,87,213],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(318,217,vec![45,87,213],index,EarleyKind::Predict(state_index)));
}
218 => {
parser.sets[index].predict(State::new(319,218,vec![217],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(320,218,vec![218,80,217],index,EarleyKind::Predict(state_index)));
}
219 => {
parser.sets[index].predict(State::new(321,219,vec![218],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(322,219,vec![218,80],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(323,219,vec![218,80,84],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(324,219,vec![84],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(325,219,vec![],index,EarleyKind::Predict(state_index)));
}
220 => {
parser.sets[index].predict(State::new(326,220,vec![221],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(327,220,vec![221,80],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(328,220,vec![221,84],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(329,220,vec![221,80,84],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(330,220,vec![221,84,80,221],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(331,220,vec![221,84,80,221,80],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(332,220,vec![221,80,84,80,221],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(333,220,vec![221,80,84,80,221,80],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(334,220,vec![84,80,221],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(335,220,vec![84,80,221,80],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(336,220,vec![84],index,EarleyKind::Predict(state_index)));
}
221 => {
parser.sets[index].predict(State::new(337,221,vec![213],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(338,221,vec![221,80,213],index,EarleyKind::Predict(state_index)));
}
222 => {
parser.sets[index].predict(State::new(339,222,vec![223],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(340,222,vec![223,80],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(341,222,vec![223,84],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(342,222,vec![223,80,84],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(343,222,vec![223,84,80,223],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(344,222,vec![223,84,80,223,80],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(345,222,vec![223,80,84,80,223],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(346,222,vec![223,80,84,80,223,80],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(347,222,vec![84,80,223],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(348,222,vec![84,80,223,80],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(349,222,vec![84],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(350,222,vec![],index,EarleyKind::Predict(state_index)));
}
223 => {
parser.sets[index].predict(State::new(351,223,vec![213],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(352,223,vec![223,80,213],index,EarleyKind::Predict(state_index)));
}
224 => {
parser.sets[index].predict(State::new(353,224,vec![225],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(354,224,vec![228],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(355,224,vec![101,237,277,76,86,309],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(356,224,vec![97,236,98],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(357,224,vec![97,236,80,98],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(358,224,vec![97,98],index,EarleyKind::Predict(state_index)));
}
225 => {
parser.sets[index].predict(State::new(359,225,vec![208],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(360,225,vec![86,208],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(361,225,vec![14,86,208],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(362,225,vec![208,91,308,313],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(363,225,vec![86,208,91,308,313],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(364,225,vec![22,224],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(365,225,vec![93,232,224],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(366,225,vec![82,224],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(367,225,vec![82,2,224],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(368,225,vec![81,224],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(369,225,vec![81,2,224],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(370,225,vec![82,257,231,224],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(371,225,vec![95,224,96],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(372,225,vec![95,224,80,84,271,96],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(373,225,vec![95,224,90,271,96],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(374,225,vec![24,97,271,98],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(375,225,vec![77],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(376,225,vec![226],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(377,225,vec![229],index,EarleyKind::Predict(state_index)));
}
226 => {
parser.sets[index].predict(State::new(378,226,vec![12,227],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(379,226,vec![11,12,227],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(380,226,vec![5,12,227],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(381,226,vec![11,5,12,227],index,EarleyKind::Predict(state_index)));
}
227 => {
parser.sets[index].predict(State::new(382,227,vec![200,184,199],index,EarleyKind::Predict(state_index)));
}
228 => {
parser.sets[index].predict(State::new(383,228,vec![11,79,195,79,248,199],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(384,228,vec![79,195,79,248,199],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(385,228,vec![11,78,248,199],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(386,228,vec![78,248,199],index,EarleyKind::Predict(state_index)));
}
229 => {
parser.sets[index].predict(State::new(387,229,vec![16,101,254,76,230],index,EarleyKind::Predict(state_index)));
}
230 => {
parser.sets[index].predict(State::new(388,230,vec![226],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(389,230,vec![258],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(390,230,vec![228],index,EarleyKind::Predict(state_index)));
}
231 => {
parser.sets[index].predict(State::new(391,231,vec![2],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(392,231,vec![],index,EarleyKind::Predict(state_index)));
}
232 => {
parser.sets[index].predict(State::new(393,232,vec![2],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(394,232,vec![3],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(395,232,vec![],index,EarleyKind::Predict(state_index)));
}
233 => {
parser.sets[index].predict(State::new(396,233,vec![234,212],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(397,233,vec![234,80,236,212],index,EarleyKind::Predict(state_index)));
}
234 => {
parser.sets[index].predict(State::new(398,234,vec![236,6,258,76,86,309],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(399,234,vec![236,6,258,76,86,309,102,242],index,EarleyKind::Predict(state_index)));
}
235 => {
parser.sets[index].predict(State::new(400,235,vec![236],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(401,235,vec![236,80],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(402,235,vec![],index,EarleyKind::Predict(state_index)));
}
236 => {
parser.sets[index].predict(State::new(403,236,vec![237],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(404,236,vec![236,80,237],index,EarleyKind::Predict(state_index)));
}
237 => {
parser.sets[index].predict(State::new(405,237,vec![238],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(406,237,vec![237,102,238],index,EarleyKind::Predict(state_index)));
}
238 => {
parser.sets[index].predict(State::new(407,238,vec![224],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(408,238,vec![257],index,EarleyKind::Predict(state_index)));
}
239 => {
parser.sets[index].predict(State::new(409,239,vec![240],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(410,239,vec![239,102,240],index,EarleyKind::Predict(state_index)));
}
240 => {
parser.sets[index].predict(State::new(411,240,vec![225],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(412,240,vec![257],index,EarleyKind::Predict(state_index)));
}
241 => {
parser.sets[index].predict(State::new(413,241,vec![87,242],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(414,241,vec![],index,EarleyKind::Predict(state_index)));
}
242 => {
parser.sets[index].predict(State::new(415,242,vec![243],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(416,242,vec![],index,EarleyKind::Predict(state_index)));
}
243 => {
parser.sets[index].predict(State::new(417,243,vec![244],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(418,243,vec![243,102,244],index,EarleyKind::Predict(state_index)));
}
244 => {
parser.sets[index].predict(State::new(419,244,vec![16,101,254,76,250],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(420,244,vec![250],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(421,244,vec![94,16,101,254,76,250],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(422,244,vec![94,250],index,EarleyKind::Predict(state_index)));
}
245 => {
parser.sets[index].predict(State::new(423,245,vec![246],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(424,245,vec![245,80,246],index,EarleyKind::Predict(state_index)));
}
246 => {
parser.sets[index].predict(State::new(425,246,vec![309,63,224],index,EarleyKind::Predict(state_index)));
}
247 => {
parser.sets[index].predict(State::new(426,247,vec![309,241,253],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(427,247,vec![309,94,309,241,253],index,EarleyKind::Predict(state_index)));
}
248 => {
parser.sets[index].predict(State::new(428,248,vec![87,249],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(429,248,vec![],index,EarleyKind::Predict(state_index)));
}
249 => {
parser.sets[index].predict(State::new(430,249,vec![249],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(431,249,vec![249,102,250],index,EarleyKind::Predict(state_index)));
}
250 => {
parser.sets[index].predict(State::new(432,250,vec![257],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(433,250,vec![258],index,EarleyKind::Predict(state_index)));
}
251 => {
parser.sets[index].predict(State::new(434,251,vec![87,252],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(435,251,vec![],index,EarleyKind::Predict(state_index)));
}
252 => {
parser.sets[index].predict(State::new(436,252,vec![257],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(437,252,vec![252,102,257],index,EarleyKind::Predict(state_index)));
}
253 => {
parser.sets[index].predict(State::new(438,253,vec![63,237],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(439,253,vec![],index,EarleyKind::Predict(state_index)));
}
254 => {
parser.sets[index].predict(State::new(440,254,vec![255],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(441,254,vec![255,80],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(442,254,vec![],index,EarleyKind::Predict(state_index)));
}
255 => {
parser.sets[index].predict(State::new(443,255,vec![256],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(444,255,vec![255,80,256],index,EarleyKind::Predict(state_index)));
}
256 => {
parser.sets[index].predict(State::new(445,256,vec![48,251],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(446,256,vec![25],index,EarleyKind::Predict(state_index)));
}
257 => {
parser.sets[index].predict(State::new(447,257,vec![48],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(448,257,vec![25],index,EarleyKind::Predict(state_index)));
}
258 => {
parser.sets[index].predict(State::new(449,258,vec![208],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(450,258,vec![86,208],index,EarleyKind::Predict(state_index)));
}
259 => {
parser.sets[index].predict(State::new(451,259,vec![99,107,261,100],index,EarleyKind::Predict(state_index)));
}
260 => {
parser.sets[index].predict(State::new(452,260,vec![99,261,100],index,EarleyKind::Predict(state_index)));
}
261 => {
parser.sets[index].predict(State::new(453,261,vec![262],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(454,261,vec![262,270],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(455,261,vec![270],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(456,261,vec![],index,EarleyKind::Predict(state_index)));
}
262 => {
parser.sets[index].predict(State::new(457,262,vec![263],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(458,262,vec![262,263],index,EarleyKind::Predict(state_index)));
}
263 => {
parser.sets[index].predict(State::new(459,263,vec![110,305],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(460,263,vec![120],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(461,263,vec![13,120],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(462,263,vec![111,120],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(463,263,vec![111,13,120],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(464,263,vec![289],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(465,263,vec![110,260],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(466,263,vec![270,90],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(467,263,vec![111,270,90],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(468,263,vec![90],index,EarleyKind::Predict(state_index)));
}
264 => {
parser.sets[index].predict(State::new(469,264,vec![266],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(470,264,vec![266,80],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(471,264,vec![],index,EarleyKind::Predict(state_index)));
}
265 => {
parser.sets[index].predict(State::new(472,265,vec![271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(473,265,vec![],index,EarleyKind::Predict(state_index)));
}
266 => {
parser.sets[index].predict(State::new(474,266,vec![271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(475,266,vec![266,80,271],index,EarleyKind::Predict(state_index)));
}
267 => {
parser.sets[index].predict(State::new(476,267,vec![268],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(477,267,vec![86,268],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(478,267,vec![14,86,268],index,EarleyKind::Predict(state_index)));
}
268 => {
parser.sets[index].predict(State::new(479,268,vec![309],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(480,268,vec![21],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(481,268,vec![268,86,309],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(482,268,vec![268,86,21],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(483,268,vec![268,86,209],index,EarleyKind::Predict(state_index)));
}
269 => {
parser.sets[index].predict(State::new(484,269,vec![267,91,308,314],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(485,269,vec![267,91,308,316],index,EarleyKind::Predict(state_index)));
}
270 => {
parser.sets[index].predict(State::new(486,270,vec![306],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(487,270,vec![267],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(488,270,vec![14],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(489,270,vec![269],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(490,270,vec![267,99,283,100],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(491,270,vec![270,94],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(492,270,vec![270,85,268],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(493,270,vec![270,85,45],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(494,270,vec![270,95,265,96],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(495,270,vec![270,97,264,98],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(496,270,vec![95,282,96],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(497,270,vec![97,264,98],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(498,270,vec![26],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(499,270,vec![26,257],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(500,270,vec![27],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(501,270,vec![27,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(502,270,vec![28],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(503,270,vec![28,257],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(504,270,vec![29],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(505,270,vec![29,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(506,270,vec![270,64,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(507,270,vec![270,63,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(508,270,vec![270,101,54,101,63,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(509,270,vec![270,76,54,76,63,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(510,270,vec![270,68,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(511,270,vec![270,69,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(512,270,vec![270,70,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(513,270,vec![270,71,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(514,270,vec![270,72,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(515,270,vec![270,73,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(516,270,vec![270,74,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(517,270,vec![270,75,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(518,270,vec![270,78,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(519,270,vec![270,81,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(520,270,vec![270,61,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(521,270,vec![270,62,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(522,270,vec![270,101,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(523,270,vec![270,76,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(524,270,vec![270,66,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(525,270,vec![270,67,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(526,270,vec![270,79,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(527,270,vec![270,88,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(528,270,vec![270,82,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(529,270,vec![270,101,54,101,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(530,270,vec![270,76,54,76,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(531,270,vec![270,102,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(532,270,vec![270,103,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(533,270,vec![270,93,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(534,270,vec![270,104,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(535,270,vec![270,89,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(536,270,vec![270,84],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(537,270,vec![270,84,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(538,270,vec![84,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(539,270,vec![84],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(540,270,vec![270,6,224],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(541,270,vec![270,87,224],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(542,270,vec![22,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(543,270,vec![275],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(544,270,vec![274],index,EarleyKind::Predict(state_index)));
}
271 => {
parser.sets[index].predict(State::new(545,271,vec![306],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(546,271,vec![267],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(547,271,vec![14],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(548,271,vec![269],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(549,271,vec![267,99,283,100],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(550,271,vec![271,94],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(551,271,vec![271,85,268],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(552,271,vec![271,85,45],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(553,271,vec![271,95,265,96],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(554,271,vec![271,97,264,98],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(555,271,vec![97,264,98],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(556,271,vec![95,282,96],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(557,271,vec![26],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(558,271,vec![26,309],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(559,271,vec![27],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(560,271,vec![27,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(561,271,vec![28],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(562,271,vec![28,309],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(563,271,vec![29],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(564,271,vec![29,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(565,271,vec![271,64,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(566,271,vec![271,63,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(567,271,vec![271,101,54,101,63,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(568,271,vec![271,76,54,76,63,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(569,271,vec![271,68,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(570,271,vec![271,69,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(571,271,vec![271,70,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(572,271,vec![271,71,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(573,271,vec![271,72,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(574,271,vec![271,73,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(575,271,vec![271,74,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(576,271,vec![271,75,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(577,271,vec![271,78,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(578,271,vec![271,81,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(579,271,vec![271,61,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(580,271,vec![271,62,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(581,271,vec![271,101,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(582,271,vec![271,76,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(583,271,vec![271,66,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(584,271,vec![271,67,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(585,271,vec![271,79,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(586,271,vec![271,88,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(587,271,vec![271,82,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(588,271,vec![271,101,54,101,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(589,271,vec![271,76,54,76,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(590,271,vec![271,102,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(591,271,vec![271,103,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(592,271,vec![271,93,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(593,271,vec![271,104,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(594,271,vec![271,89,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(595,271,vec![271,84],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(596,271,vec![271,84,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(597,271,vec![84,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(598,271,vec![84],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(599,271,vec![271,6,224],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(600,271,vec![271,87,224],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(601,271,vec![22,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(602,271,vec![275],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(603,271,vec![288],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(604,271,vec![260],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(605,271,vec![274],index,EarleyKind::Predict(state_index)));
}
272 => {
parser.sets[index].predict(State::new(606,272,vec![306],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(607,272,vec![267],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(608,272,vec![14],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(609,272,vec![269],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(610,272,vec![272,94],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(611,272,vec![272,85,268],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(612,272,vec![272,85,45],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(613,272,vec![272,95,265,96],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(614,272,vec![272,97,264,98],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(615,272,vec![95,282,96],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(616,272,vec![97,264,98],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(617,272,vec![26],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(618,272,vec![26,309],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(619,272,vec![27],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(620,272,vec![27,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(621,272,vec![28],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(622,272,vec![28,309],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(623,272,vec![29],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(624,272,vec![29,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(625,272,vec![272,64,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(626,272,vec![272,63,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(627,272,vec![272,101,54,101,63,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(628,272,vec![272,76,54,76,63,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(629,272,vec![272,68,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(630,272,vec![272,69,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(631,272,vec![272,70,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(632,272,vec![272,71,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(633,272,vec![272,72,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(634,272,vec![272,73,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(635,272,vec![272,74,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(636,272,vec![272,75,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(637,272,vec![272,78,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(638,272,vec![272,81,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(639,272,vec![272,61,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(640,272,vec![272,62,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(641,272,vec![272,101,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(642,272,vec![272,76,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(643,272,vec![272,66,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(644,272,vec![272,67,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(645,272,vec![272,79,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(646,272,vec![272,88,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(647,272,vec![272,82,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(648,272,vec![272,101,54,101,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(649,272,vec![272,76,54,76,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(650,272,vec![272,102,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(651,272,vec![272,103,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(652,272,vec![272,93,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(653,272,vec![272,104,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(654,272,vec![272,89,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(655,272,vec![272,84],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(656,272,vec![272,84,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(657,272,vec![84,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(658,272,vec![84],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(659,272,vec![272,6,224],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(660,272,vec![272,87,224],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(661,272,vec![22,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(662,272,vec![275],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(663,272,vec![288],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(664,272,vec![260],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(665,272,vec![273],index,EarleyKind::Predict(state_index)));
}
273 => {
parser.sets[index].predict(State::new(666,273,vec![103,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(667,273,vec![91,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(668,273,vec![93,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(669,273,vec![82,231,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(670,273,vec![81,231,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(671,273,vec![280],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(672,273,vec![30,280],index,EarleyKind::Predict(state_index)));
}
274 => {
parser.sets[index].predict(State::new(673,274,vec![103,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(674,274,vec![91,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(675,274,vec![93,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(676,274,vec![82,231,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(677,274,vec![81,231,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(678,274,vec![278],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(679,274,vec![30,278],index,EarleyKind::Predict(state_index)));
}
275 => {
parser.sets[index].predict(State::new(680,275,vec![101,237,277,76,86,309,276],index,EarleyKind::Predict(state_index)));
}
276 => {
parser.sets[index].predict(State::new(681,276,vec![86,209],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(682,276,vec![],index,EarleyKind::Predict(state_index)));
}
277 => {
parser.sets[index].predict(State::new(683,277,vec![6,258],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(684,277,vec![],index,EarleyKind::Predict(state_index)));
}
278 => {
parser.sets[index].predict(State::new(685,278,vec![78,199,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(686,278,vec![79,79,199,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(687,278,vec![79,190,79,199,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(688,278,vec![79,190,78,279],index,EarleyKind::Predict(state_index)));
}
279 => {
parser.sets[index].predict(State::new(689,279,vec![79,199,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(690,279,vec![190,79,199,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(691,279,vec![190,78,279],index,EarleyKind::Predict(state_index)));
}
280 => {
parser.sets[index].predict(State::new(692,280,vec![78,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(693,280,vec![79,79,199,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(694,280,vec![79,190,79,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(695,280,vec![79,190,78,281],index,EarleyKind::Predict(state_index)));
}
281 => {
parser.sets[index].predict(State::new(696,281,vec![79,199,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(697,281,vec![190,79,199,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(698,281,vec![190,78,281],index,EarleyKind::Predict(state_index)));
}
282 => {
parser.sets[index].predict(State::new(699,282,vec![264],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(700,282,vec![266,90,271],index,EarleyKind::Predict(state_index)));
}
283 => {
parser.sets[index].predict(State::new(701,283,vec![285],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(702,283,vec![285,80],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(703,283,vec![284,287],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(704,283,vec![],index,EarleyKind::Predict(state_index)));
}
284 => {
parser.sets[index].predict(State::new(705,284,vec![285],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(706,284,vec![285,80],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(707,284,vec![],index,EarleyKind::Predict(state_index)));
}
285 => {
parser.sets[index].predict(State::new(708,285,vec![286],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(709,285,vec![285,80,286],index,EarleyKind::Predict(state_index)));
}
286 => {
parser.sets[index].predict(State::new(710,286,vec![309],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(711,286,vec![309,87,271],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(712,286,vec![45,87,271],index,EarleyKind::Predict(state_index)));
}
287 => {
parser.sets[index].predict(State::new(713,287,vec![84,271],index,EarleyKind::Predict(state_index)));
}
288 => {
parser.sets[index].predict(State::new(714,288,vec![291],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(715,288,vec![297],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(716,288,vec![298],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(717,288,vec![300],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(718,288,vec![301],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(719,288,vec![302],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(720,288,vec![303],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(721,288,vec![11,260],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(722,288,vec![267,91,308,315],index,EarleyKind::Predict(state_index)));
}
289 => {
parser.sets[index].predict(State::new(723,289,vec![288],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(724,289,vec![290],index,EarleyKind::Predict(state_index)));
}
290 => {
parser.sets[index].predict(State::new(725,290,vec![288,85,268],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(726,290,vec![290,85,268],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(727,290,vec![288,85,268,95,265,96],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(728,290,vec![290,85,268,95,265,96],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(729,290,vec![288,85,268,97,264,98],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(730,290,vec![290,85,268,97,264,98],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(731,290,vec![288,85,45],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(732,290,vec![290,85,45],index,EarleyKind::Predict(state_index)));
}
291 => {
parser.sets[index].predict(State::new(733,291,vec![31,272,99,100],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(734,291,vec![31,272,99,292,100],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(735,291,vec![31,272,99,292,294,100],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(736,291,vec![31,272,99,294,100],index,EarleyKind::Predict(state_index)));
}
292 => {
parser.sets[index].predict(State::new(737,292,vec![293],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(738,292,vec![292,293],index,EarleyKind::Predict(state_index)));
}
293 => {
parser.sets[index].predict(State::new(739,293,vec![294,80],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(740,293,vec![295],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(741,293,vec![295,80],index,EarleyKind::Predict(state_index)));
}
294 => {
parser.sets[index].predict(State::new(742,294,vec![110,214,296,60,270],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(743,294,vec![110,214,296,60,290],index,EarleyKind::Predict(state_index)));
}
295 => {
parser.sets[index].predict(State::new(744,295,vec![110,214,296,60,260],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(745,295,vec![110,214,296,60,288],index,EarleyKind::Predict(state_index)));
}
296 => {
parser.sets[index].predict(State::new(746,296,vec![32,272],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(747,296,vec![],index,EarleyKind::Predict(state_index)));
}
297 => {
parser.sets[index].predict(State::new(748,297,vec![32,272,260],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(749,297,vec![32,272,260,33,299],index,EarleyKind::Predict(state_index)));
}
298 => {
parser.sets[index].predict(State::new(750,298,vec![32,34,213,63,272,260],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(751,298,vec![32,34,213,63,272,260,33,299],index,EarleyKind::Predict(state_index)));
}
299 => {
parser.sets[index].predict(State::new(752,299,vec![260],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(753,299,vec![297],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(754,299,vec![298],index,EarleyKind::Predict(state_index)));
}
300 => {
parser.sets[index].predict(State::new(755,300,vec![304,35,272,260],index,EarleyKind::Predict(state_index)));
}
301 => {
parser.sets[index].predict(State::new(756,301,vec![304,35,34,213,63,272,260],index,EarleyKind::Predict(state_index)));
}
302 => {
parser.sets[index].predict(State::new(757,302,vec![304,36,260],index,EarleyKind::Predict(state_index)));
}
303 => {
parser.sets[index].predict(State::new(758,303,vec![304,16,213,37,272,260],index,EarleyKind::Predict(state_index)));
}
304 => {
parser.sets[index].predict(State::new(759,304,vec![257,87],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(760,304,vec![],index,EarleyKind::Predict(state_index)));
}
305 => {
parser.sets[index].predict(State::new(761,305,vec![34,213,129,130,90],index,EarleyKind::Predict(state_index)));
}
306 => {
parser.sets[index].predict(State::new(762,306,vec![46],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(763,306,vec![47],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(764,306,vec![45],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(765,306,vec![49],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(766,306,vec![38],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(767,306,vec![39],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(768,306,vec![307],index,EarleyKind::Predict(state_index)));
}
307 => {
parser.sets[index].predict(State::new(769,307,vec![50],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(770,307,vec![51],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(771,307,vec![52],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(772,307,vec![53],index,EarleyKind::Predict(state_index)));
}
308 => {
parser.sets[index].predict(State::new(773,308,vec![],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(774,308,vec![309],index,EarleyKind::Predict(state_index)));
}
309 => {
parser.sets[index].predict(State::new(775,309,vec![57],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(776,309,vec![40],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(777,309,vec![18],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(778,309,vec![9],index,EarleyKind::Predict(state_index)));
}
310 => {
parser.sets[index].predict(State::new(779,310,vec![54],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(780,310,vec![66],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(781,310,vec![61],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(782,310,vec![62],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(783,310,vec![67],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(784,310,vec![81],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(785,310,vec![78],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(786,310,vec![64],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(787,310,vec![68],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(788,310,vec![69],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(789,310,vec![70],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(790,310,vec![71],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(791,310,vec![72],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(792,310,vec![73],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(793,310,vec![74],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(794,310,vec![75],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(795,310,vec![84],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(796,310,vec![83],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(797,310,vec![86],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(798,310,vec![65],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(799,310,vec![60],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(800,310,vec![46],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(801,310,vec![47],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(802,310,vec![45],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(803,310,vec![49],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(804,310,vec![50],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(805,310,vec![51],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(806,310,vec![52],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(807,310,vec![53],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(808,310,vec![57],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(809,310,vec![77],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(810,310,vec![48],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(811,310,vec![14],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(812,310,vec![1],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(813,310,vec![6],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(814,310,vec![28],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(815,310,vec![40],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(816,310,vec![4],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(817,310,vec![18],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(818,310,vec![33],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(819,310,vec![8],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(820,310,vec![5],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(821,310,vec![39],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(822,310,vec![12],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(823,310,vec![16],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(824,310,vec![32],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(825,310,vec![19],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(826,310,vec![37],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(827,310,vec![34],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(828,310,vec![36],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(829,310,vec![31],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(830,310,vec![10],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(831,310,vec![30],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(832,310,vec![2],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(833,310,vec![13],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(834,310,vec![23],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(835,310,vec![27],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(836,310,vec![7],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(837,310,vec![21],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(838,310,vec![38],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(839,310,vec![17],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(840,310,vec![15],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(841,310,vec![9],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(842,310,vec![11],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(843,310,vec![41],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(844,310,vec![35],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(845,310,vec![29],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(846,310,vec![26],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(847,310,vec![22],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(848,310,vec![3],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(849,310,vec![20],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(850,310,vec![24],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(851,310,vec![55],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(852,310,vec![56],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(853,310,vec![58],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(854,310,vec![25],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(855,310,vec![90],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(856,310,vec![80],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(857,310,vec![85],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(858,310,vec![92],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(859,310,vec![59],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(860,310,vec![87],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(861,310,vec![63],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(862,310,vec![94],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(863,310,vec![91],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(864,310,vec![101],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(865,310,vec![76],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(866,310,vec![103],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(867,310,vec![82],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(868,310,vec![79],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(869,310,vec![102],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(870,310,vec![93],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(871,310,vec![104],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(872,310,vec![88],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(873,310,vec![89],index,EarleyKind::Predict(state_index)));
}
311 => {
parser.sets[index].predict(State::new(874,311,vec![],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(875,311,vec![311,312],index,EarleyKind::Predict(state_index)));
}
312 => {
parser.sets[index].predict(State::new(876,312,vec![313],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(877,312,vec![310],index,EarleyKind::Predict(state_index)));
}
313 => {
parser.sets[index].predict(State::new(878,313,vec![314],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(879,313,vec![315],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(880,313,vec![316],index,EarleyKind::Predict(state_index)));
}
314 => {
parser.sets[index].predict(State::new(881,314,vec![97,311,98],index,EarleyKind::Predict(state_index)));
}
315 => {
parser.sets[index].predict(State::new(882,315,vec![99,311,100],index,EarleyKind::Predict(state_index)));
}
316 => {
parser.sets[index].predict(State::new(883,316,vec![95,311,96],index,EarleyKind::Predict(state_index)));
}
317 => {
parser.sets[index].predict(State::new(884,317,vec![54],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(885,317,vec![],index,EarleyKind::Predict(state_index)));
}
318 => {
parser.sets[index].predict(State::new(886,318,vec![42,309,99,319,100],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(887,318,vec![42,309,97,235,98,99,319,100],index,EarleyKind::Predict(state_index)));
}
319 => {
parser.sets[index].predict(State::new(888,319,vec![320],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(889,319,vec![],index,EarleyKind::Predict(state_index)));
}
320 => {
parser.sets[index].predict(State::new(890,320,vec![321],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(891,320,vec![321,320],index,EarleyKind::Predict(state_index)));
}
321 => {
parser.sets[index].predict(State::new(892,321,vec![178],index,EarleyKind::Predict(state_index)));
}
322 => {
parser.sets[index].predict(State::new(893,322,vec![43,309,99,292,100],index,EarleyKind::Predict(state_index)));
parser.sets[index].predict(State::new(894,322,vec![43,309,97,235,98,99,292,100],index,EarleyKind::Predict(state_index)));
}
_ => panic!(""), } }//predict
#[allow(unused)]
fn compute_value(state:&mut State<Token>) { state.computed_value = Some( match state.rule { 0 => state.values[0].clone(),
1 => match &mut state.values[0..3] {
&mut [Token::MaybeShebang,Token::InnerAttrs,Token::MaybeModItems(ref items)] => Token::WholeCrate(items.clone()),
_ => panic!(""), },
2 => match &mut state.values[0..2] {
&mut [Token::MaybeShebang,Token::MaybeModItems(ref items)] => Token::WholeCrate(items.clone()),
_ => panic!(""), },
3 => match &mut state.values[0] {
Token::ShebangLine => { (); Token::MaybeShebang },
_ => panic!(""), },
4 => { (); Token::MaybeShebang },
5 => match &mut state.values[0] {
Token::InnerAttrs => { (); Token::MaybeInnerAttrs },
_ => panic!(""), },
6 => { (); Token::MaybeInnerAttrs },
7 => match &mut state.values[0] {
Token::InnerAttr => { (); Token::InnerAttrs },
_ => panic!(""), },
8 => match &mut state.values[0..2] {
&mut [Token::InnerAttrs,Token::InnerAttr] => { (); Token::InnerAttrs },
_ => panic!(""), },
9 => match &mut state.values[0..4] {
&mut [Token::Shebang,Token::LBracket,Token::MetaItem(_),Token::RBracket] => { (); Token::InnerAttr },
_ => panic!(""), },
10 => match &mut state.values[0] {
Token::InnerDocComment => { (); Token::InnerAttr },
_ => panic!(""), },
11 => match &mut state.values[0] {
Token::OuterAttrs(ref attrs) => Token::MaybeOuterAttrs(attrs.clone()),
_ => panic!(""), },
12 => Token::MaybeOuterAttrs(vec![]),
13 => match &mut state.values[0] {
Token::OuterAttr(ref kind) => Token::OuterAttrs(vec![kind . clone ()]),
_ => panic!(""), },
14 => match &mut state.values[0..2] {
&mut [Token::OuterAttrs(ref attrs),Token::OuterAttr(ref attr)] => Token::OuterAttrs({let mut new=(attrs.clone());
new.push(attr.clone()); new}),
_ => panic!(""), },
15 => match &mut state.values[0..4] {
&mut [Token::NumberSign,Token::LBracket,Token::MetaItem(ref attr),Token::RBracket] => Token::OuterAttr(attr.clone()),
_ => panic!(""), },
16 => match &mut state.values[0] {
Token::OuterDocComment(ref string) => Token::OuterAttr(AttrKind::Documentation(string.clone())),
_ => panic!(""), },
17 => match &mut state.values[0] {
Token::Ident(ref string) => Token::MetaItem(AttrKind::Flag(string.clone())),
_ => panic!(""), },
18 => match &mut state.values[0..3] {
&mut [Token::Ident(ref string),Token::Equal,Token::Lit(ref lit)] => Token::MetaItem(AttrKind::Value(string.clone(),lit.clone())),
_ => panic!(""), },
19 => match &mut state.values[0..4] {
&mut [Token::Ident(ref string),Token::LPar,Token::MetaSeq(ref seq),Token::RPar] => Token::MetaItem(AttrKind::Sequence(string.clone(),seq.clone())),
_ => panic!(""), },
20 => match &mut state.values[0..5] {
&mut [Token::Ident(ref string),Token::LPar,Token::MetaSeq(ref seq),Token::Comma,Token::RPar] => Token::MetaItem(AttrKind::Sequence(string.clone(),seq.clone())),
_ => panic!(""), },
21 => Token::MetaSeq(vec![]),
22 => match &mut state.values[0] {
Token::MetaItem(ref attr) => Token::MetaSeq(vec![attr . clone ()]),
_ => panic!(""), },
23 => match &mut state.values[0..3] {
&mut [Token::MetaSeq(ref seq),Token::Comma,Token::MetaItem(ref attr)] => Token::MetaSeq({let mut new=(seq.clone());
new.push(attr.clone()); new}),
_ => panic!(""), },
24 => match &mut state.values[0] {
Token::ModItems(ref items) => Token::MaybeModItems(items.clone()),
_ => panic!(""), },
25 => Token::MaybeModItems(vec![]),
26 => match &mut state.values[0] {
Token::ModItem(ref outer,ref item) => Token::ModItems(vec![Rc :: new (Token :: ModItem (outer . clone () , item . clone ()))]),
_ => panic!(""), },
27 => match &mut state.values[0..2] {
&mut [Token::ModItems(ref items),Token::ModItem(ref outer,ref item)] => Token::ModItems({let mut new=(items.clone());
new.push(Rc::new(Token::ModItem(outer.clone(),item.clone()))); new}),
_ => panic!(""), },
28 => match &mut state.values[0..2] {
&mut [Token::MaybeOuterAttrs(ref attrs),Token::Visibility] => Token::AttrsAndVis(attrs.clone()),
_ => panic!(""), },
29 => match &mut state.values[0..2] {
&mut [Token::AttrsAndVis(ref attrs),Token::Item(ref item)] => { let (x0,x1)=(attrs.clone(),item.clone()); Token::ModItem(x0,x1) },
_ => panic!(""), },
30 => match &mut state.values[0] {
Token::StmtItem(ref item) => Token::Item(item.clone()),
_ => panic!(""), },
31 => match &mut state.values[0] {
Token::ItemMacro(ref item) => Token::Item(item.clone()),
_ => panic!(""), },
32 => match &mut state.values[0] {
Token::ItemStatic => Token::StmtItem(ItemKind::Fixme),
_ => panic!(""), },
33 => match &mut state.values[0] {
Token::ItemConst => Token::StmtItem(ItemKind::Fixme),
_ => panic!(""), },
34 => match &mut state.values[0] {
Token::ItemType => Token::StmtItem(ItemKind::Fixme),
_ => panic!(""), },
35 => match &mut state.values[0] {
Token::BlockItem(ref item) => Token::StmtItem(item.clone()),
_ => panic!(""), },
36 => match &mut state.values[0] {
Token::ViewItem(ref view) => Token::StmtItem(ItemKind::View(view.clone())),
_ => panic!(""), },
37 => match &mut state.values[0..7] {
&mut [Token::Static,Token::Ident(_),Token::Colon,Token::Ty(_),Token::Equal,Token::Expr(_),Token::Semicolon] => { (); Token::ItemStatic },
_ => panic!(""), },
38 => match &mut state.values[0..8] {
&mut [Token::Static,Token::Mut,Token::Ident(_),Token::Colon,Token::Ty(_),Token::Equal,Token::Expr(_),Token::Semicolon] => { (); Token::ItemStatic },
_ => panic!(""), },
39 => match &mut state.values[0..6] {
&mut [Token::Const,Token::Ident(_),Token::Colon,Token::Ty(_),Token::Equal,Token::Semicolon] => { (); Token::ItemConst },
_ => panic!(""), },
40 => match &mut state.values[0..5] {
&mut [Token::PathExpr(ref s),Token::Bang,Token::MaybeIdent,Token::ParensDelimitedTokenTrees(ref trees),Token::Semicolon] => Token::ItemMacro(ItemKind::Macro(Rc::new(Token::PathExpr(s.clone())),None,Rc::new(Token::ParensDelimitedTokenTrees(trees.clone())))),
_ => panic!(""), },
41 => match &mut state.values[0..4] {
&mut [Token::PathExpr(ref s),Token::Bang,Token::MaybeIdent,Token::BracesDelimitedTokenTrees(ref trees)] => Token::ItemMacro(ItemKind::Macro(Rc::new(Token::PathExpr(s.clone())),None,Rc::new(Token::BracesDelimitedTokenTrees(trees.clone())))),
_ => panic!(""), },
42 => match &mut state.values[0..5] {
&mut [Token::PathExpr(ref s),Token::Bang,Token::MaybeIdent,Token::BracketsDelimitedTokenTrees(ref trees),Token::Semicolon] => Token::ItemMacro(ItemKind::Macro(Rc::new(Token::PathExpr(s.clone())),None,Rc::new(Token::BracketsDelimitedTokenTrees(trees.clone())))),
_ => panic!(""), },
43 => match &mut state.values[0] {
Token::UseItem(ref view) => Token::ViewItem(view.clone()),
_ => panic!(""), },
44 => match &mut state.values[0] {
Token::ExternFnItem => Token::ViewItem(ViewKind::Fixme),
_ => panic!(""), },
45 => match &mut state.values[0..4] {
&mut [Token::Extern,Token::Crate,Token::Ident(ref string),Token::Semicolon] => Token::ViewItem(ViewKind::ExternCrate(string.clone(),None)),
_ => panic!(""), },
46 => match &mut state.values[0..6] {
&mut [Token::Extern,Token::Crate,Token::Ident(ref string),Token::As,Token::Ident(ref string_as),Token::Semicolon] => Token::ViewItem(ViewKind::ExternCrate(string.clone(),Some(string_as.clone()))),
_ => panic!(""), },
47 => match &mut state.values[0..3] {
&mut [Token::Extern,Token::MaybeAbi,Token::ItemFn(_)] => { (); Token::ExternFnItem },
_ => panic!(""), },
48 => match &mut state.values[0..3] {
&mut [Token::Use,Token::ViewPath(ref view),Token::Semicolon] => Token::UseItem(view.clone()),
_ => panic!(""), },
49 => match &mut state.values[0] {
Token::PathNoTypesAllowed(ref path) => Token::ViewPath(ViewKind::Path(path.clone(),None)),
_ => panic!(""), },
50 => match &mut state.values[0..4] {
&mut [Token::PathNoTypesAllowed(ref path),Token::ModSep,Token::LBrace,Token::RBrace] => Token::ViewPath(ViewKind::Selection(Some(path.clone()),vec![])),
_ => panic!(""), },
51 => match &mut state.values[0..3] {
&mut [Token::ModSep,Token::LBrace,Token::RBrace] => Token::ViewPath(ViewKind::Selection(None,vec![])),
_ => panic!(""), },
52 => match &mut state.values[0..5] {
&mut [Token::PathNoTypesAllowed(ref path),Token::ModSep,Token::LBrace,Token::IdentsOrSelf(ref idents),Token::RBrace] => Token::ViewPath(ViewKind::Selection(Some(path.clone()),idents.clone())),
_ => panic!(""), },
53 => match &mut state.values[0..4] {
&mut [Token::ModSep,Token::LBrace,Token::IdentsOrSelf(ref idents),Token::RBrace] => Token::ViewPath(ViewKind::Selection(None,idents.clone())),
_ => panic!(""), },
54 => match &mut state.values[0..6] {
&mut [Token::PathNoTypesAllowed(ref path),Token::ModSep,Token::LBrace,Token::IdentsOrSelf(ref idents),Token::Comma,Token::RBrace] => Token::ViewPath(ViewKind::Selection(Some(path.clone()),idents.clone())),
_ => panic!(""), },
55 => match &mut state.values[0..5] {
&mut [Token::ModSep,Token::LBrace,Token::IdentsOrSelf(ref idents),Token::Comma,Token::RBrace] => Token::ViewPath(ViewKind::Selection(None,idents.clone())),
_ => panic!(""), },
56 => match &mut state.values[0..3] {
&mut [Token::PathNoTypesAllowed(ref path),Token::ModSep,Token::Star] => Token::ViewPath(ViewKind::All(Some(path.clone()))),
_ => panic!(""), },
57 => match &mut state.values[0..2] {
&mut [Token::ModSep,Token::Star] => Token::ViewPath(ViewKind::All(None)),
_ => panic!(""), },
58 => match &mut state.values[0] {
Token::Star => Token::ViewPath(ViewKind::All(None)),
_ => panic!(""), },
59 => match &mut state.values[0..2] {
&mut [Token::LBrace,Token::RBrace] => Token::ViewPath(ViewKind::Selection(None,vec![])),
_ => panic!(""), },
60 => match &mut state.values[0..3] {
&mut [Token::LBrace,Token::IdentsOrSelf(ref idents),Token::RBrace] => Token::ViewPath(ViewKind::Selection(None,idents.clone())),
_ => panic!(""), },
61 => match &mut state.values[0..4] {
&mut [Token::LBrace,Token::IdentsOrSelf(ref idents),Token::Comma,Token::RBrace] => Token::ViewPath(ViewKind::Selection(None,idents.clone())),
_ => panic!(""), },
62 => match &mut state.values[0..3] {
&mut [Token::PathNoTypesAllowed(ref path),Token::As,Token::Ident(ref string)] => Token::ViewPath(ViewKind::Path(path.clone(),Some(string.clone()))),
_ => panic!(""), },
63 => match &mut state.values[0] {
Token::ItemFn(ref item) => Token::BlockItem(item.clone()),
_ => panic!(""), },
64 => match &mut state.values[0] {
Token::ItemUnsafeFn => Token::BlockItem(ItemKind::Fixme),
_ => panic!(""), },
65 => match &mut state.values[0] {
Token::ItemMod => Token::BlockItem(ItemKind::Fixme),
_ => panic!(""), },
66 => match &mut state.values[0] {
Token::ItemForeignMod => Token::BlockItem(ItemKind::Fixme),
_ => panic!(""), },
67 => match &mut state.values[0] {
Token::ItemStruct(ref item) => Token::BlockItem(item.clone()),
_ => panic!(""), },
68 => match &mut state.values[0] {
Token::ItemEnum(ref item) => Token::BlockItem(item.clone()),
_ => panic!(""), },
69 => match &mut state.values[0] {
Token::ItemUnion => Token::BlockItem(ItemKind::Fixme),
_ => panic!(""), },
70 => match &mut state.values[0] {
Token::ItemTrait => Token::BlockItem(ItemKind::Fixme),
_ => panic!(""), },
71 => match &mut state.values[0] {
Token::ItemImpl(ref item) => Token::BlockItem(item.clone()),
_ => panic!(""), },
72 => match &mut state.values[0] {
Token::ItemTerminal(ref item) => Token::BlockItem(item.clone()),
_ => panic!(""), },
73 => match &mut state.values[0] {
Token::ItemNonterminal(ref item) => Token::BlockItem(item.clone()),
_ => panic!(""), },
74 => match &mut state.values[0..2] {
&mut [Token::Colon,Token::TySum(ref qtype)] => Token::MaybeTyAscription(Some(qtype.clone())),
_ => panic!(""), },
75 => Token::MaybeTyAscription(None),
76 => match &mut state.values[0..2] {
&mut [Token::Equal,Token::Expr(ref expr)] => Token::MaybeInitExpr(Some(expr.clone())),
_ => panic!(""), },
77 => Token::MaybeInitExpr(None),
78 => match &mut state.values[0..5] {
&mut [Token::Struct,Token::Ident(ref name),Token::GenericParams(ref lifetimes,ref gp),Token::MaybeWhereClause,Token::StructDeclArgs(ref fields)] => Token::ItemStruct(ItemKind::Struct(name.clone(),lifetimes.clone(),gp.clone(),fields.clone())),
_ => panic!(""), },
79 => match &mut state.values[0..6] {
&mut [Token::Struct,Token::Ident(_),Token::GenericParams(_,_),Token::StructTupleArgs,Token::MaybeWhereClause,Token::Semicolon] => Token::ItemStruct(ItemKind::Fixme),
_ => panic!(""), },
80 => match &mut state.values[0..5] {
&mut [Token::Struct,Token::Ident(_),Token::GenericParams(_,_),Token::MaybeWhereClause,Token::Semicolon] => Token::ItemStruct(ItemKind::Fixme),
_ => panic!(""), },
81 => match &mut state.values[0..3] {
&mut [Token::LBrace,Token::StructDeclFields(ref fields),Token::RBrace] => Token::StructDeclArgs(fields.clone()),
_ => panic!(""), },
82 => match &mut state.values[0..4] {
&mut [Token::LBrace,Token::StructDeclFields(ref fields),Token::Comma,Token::RBrace] => Token::StructDeclArgs(fields.clone()),
_ => panic!(""), },
83 => match &mut state.values[0..3] {
&mut [Token::LPar,Token::StructTupleFields,Token::RPar] => { (); Token::StructTupleArgs },
_ => panic!(""), },
84 => match &mut state.values[0..4] {
&mut [Token::LPar,Token::StructTupleFields,Token::RPar,Token::Comma] => { (); Token::StructTupleArgs },
_ => panic!(""), },
85 => match &mut state.values[0] {
Token::StructDeclField(ref string,ref t) => Token::StructDeclFields(vec![(string . clone () , t . clone ())]),
_ => panic!(""), },
86 => match &mut state.values[0..3] {
&mut [Token::StructDeclFields(ref list),Token::Comma,Token::StructDeclField(ref string,ref t)] => Token::StructDeclFields({let mut new=(list.clone());
new.push((string.clone(),t.clone())); new}),
_ => panic!(""), },
87 => Token::StructDeclFields(vec![]),
88 => match &mut state.values[0..4] {
&mut [Token::AttrsAndVis(_),Token::Ident(ref string),Token::Colon,Token::TySum(ref t)] => { let (x0,x1)=(string.clone(),t.clone()); Token::StructDeclField(x0,x1) },
_ => panic!(""), },
89 => match &mut state.values[0] {
Token::StructTupleField => { (); Token::StructTupleFields },
_ => panic!(""), },
90 => match &mut state.values[0..3] {
&mut [Token::StructTupleFields,Token::Comma,Token::StructTupleField] => { (); Token::StructTupleFields },
_ => panic!(""), },
91 => { (); Token::StructTupleFields },
92 => match &mut state.values[0..2] {
&mut [Token::AttrsAndVis(_),Token::TySum(_)] => { (); Token::StructTupleField },
_ => panic!(""), },
93 => match &mut state.values[0..7] {
&mut [Token::Enum,Token::Ident(ref id),Token::GenericParams(ref lifetimes,ref params),Token::MaybeWhereClause,Token::LBrace,Token::EnumDefs(ref defs),Token::RBrace] => Token::ItemEnum(ItemKind::Enum(id.clone(),lifetimes.clone(),params.clone(),defs.clone())),
_ => panic!(""), },
94 => match &mut state.values[0..8] {
&mut [Token::Enum,Token::Ident(ref id),Token::GenericParams(ref lifetimes,ref params),Token::MaybeWhereClause,Token::LBrace,Token::EnumDefs(ref defs),Token::Comma,Token::RBrace] => Token::ItemEnum(ItemKind::Enum(id.clone(),lifetimes.clone(),params.clone(),defs.clone())),
_ => panic!(""), },
95 => match &mut state.values[0] {
Token::EnumDef(ref id,ref arguments) => Token::EnumDefs(vec![(id . clone () , arguments . clone ())]),
_ => panic!(""), },
96 => match &mut state.values[0..3] {
&mut [Token::EnumDefs(ref list),Token::Comma,Token::EnumDef(ref id,ref arguments)] => Token::EnumDefs({let mut new=(list.clone());
new.push((id.clone(),arguments.clone())); new}),
_ => panic!(""), },
97 => Token::EnumDefs(vec![]),
98 => match &mut state.values[0..3] {
&mut [Token::AttrsAndVis(_),Token::Ident(ref string),Token::EnumArgs(ref arguments)] => { let (x0,x1)=(string.clone(),arguments.clone()); Token::EnumDef(x0,x1) },
_ => panic!(""), },
99 => match &mut state.values[0..3] {
&mut [Token::LBrace,Token::StructDeclFields(_),Token::RBrace] => Token::EnumArgs(vec![]),
_ => panic!(""), },
100 => match &mut state.values[0..4] {
&mut [Token::LBrace,Token::StructDeclFields(_),Token::Comma,Token::RBrace] => Token::EnumArgs(vec![]),
_ => panic!(""), },
101 => match &mut state.values[0..3] {
&mut [Token::LPar,Token::MaybeTySums(ref list),Token::RPar] => Token::EnumArgs(list.clone()),
_ => panic!(""), },
102 => match &mut state.values[0..2] {
&mut [Token::Equal,Token::Expr(_)] => Token::EnumArgs(vec![]),
_ => panic!(""), },
103 => Token::EnumArgs(vec![]),
104 => match &mut state.values[0..7] {
&mut [Token::Union,Token::Ident(_),Token::GenericParams(_,_),Token::MaybeWhereClause,Token::LBrace,Token::StructDeclFields(_),Token::RBrace] => { (); Token::ItemUnion },
_ => panic!(""), },
105 => match &mut state.values[0..8] {
&mut [Token::Union,Token::Ident(_),Token::GenericParams(_,_),Token::MaybeWhereClause,Token::LBrace,Token::StructDeclFields(_),Token::Comma,Token::RBrace] => { (); Token::ItemUnion },
_ => panic!(""), },
106 => match &mut state.values[0..3] {
&mut [Token::Mod,Token::Ident(_),Token::Semicolon] => { (); Token::ItemMod },
_ => panic!(""), },
107 => match &mut state.values[0..5] {
&mut [Token::Mod,Token::Ident(_),Token::LBrace,Token::MaybeModItems(_),Token::RBrace] => { (); Token::ItemMod },
_ => panic!(""), },
108 => match &mut state.values[0..6] {
&mut [Token::Mod,Token::Ident(_),Token::LBrace,Token::InnerAttrs,Token::MaybeModItems(_),Token::RBrace] => { (); Token::ItemMod },
_ => panic!(""), },
109 => match &mut state.values[0..5] {
&mut [Token::Extern,Token::MaybeAbi,Token::LBrace,Token::MaybeForeignItems,Token::RBrace] => { (); Token::ItemForeignMod },
_ => panic!(""), },
110 => match &mut state.values[0..6] {
&mut [Token::Extern,Token::MaybeAbi,Token::LBrace,Token::InnerAttrs,Token::MaybeForeignItems,Token::RBrace] => { (); Token::ItemForeignMod },
_ => panic!(""), },
111 => match &mut state.values[0] {
Token::Str(_) => { (); Token::MaybeAbi },
_ => panic!(""), },
112 => { (); Token::MaybeAbi },
113 => match &mut state.values[0] {
Token::ForeignItems => { (); Token::MaybeForeignItems },
_ => panic!(""), },
114 => { (); Token::MaybeForeignItems },
115 => match &mut state.values[0] {
Token::ForeignItem => { (); Token::ForeignItems },
_ => panic!(""), },
116 => match &mut state.values[0..2] {
&mut [Token::ForeignItems,Token::ForeignItem] => { (); Token::ForeignItems },
_ => panic!(""), },
117 => match &mut state.values[0..3] {
&mut [Token::AttrsAndVis(_),Token::Static,Token::ItemForeignStatic] => { (); Token::ForeignItem },
_ => panic!(""), },
118 => match &mut state.values[0..2] {
&mut [Token::AttrsAndVis(_),Token::ItemForeignFn] => { (); Token::ForeignItem },
_ => panic!(""), },
119 => match &mut state.values[0..3] {
&mut [Token::AttrsAndVis(_),Token::Unsafe,Token::ItemForeignFn] => { (); Token::ForeignItem },
_ => panic!(""), },
120 => match &mut state.values[0..5] {
&mut [Token::MaybeMut(_),Token::Ident(_),Token::Colon,Token::Ty(_),Token::Semicolon] => { (); Token::ItemForeignStatic },
_ => panic!(""), },
121 => match &mut state.values[0..6] {
&mut [Token::FN,Token::Ident(_),Token::GenericParams(_,_),Token::FnDeclAllowVariadic,Token::MaybeWhereClause,Token::Semicolon] => { (); Token::ItemForeignFn },
_ => panic!(""), },
122 => match &mut state.values[0..2] {
&mut [Token::FnParamsAllowVariadic,Token::RetTy(_)] => { (); Token::FnDeclAllowVariadic },
_ => panic!(""), },
123 => match &mut state.values[0..2] {
&mut [Token::LPar,Token::RPar] => { (); Token::FnParamsAllowVariadic },
_ => panic!(""), },
124 => match &mut state.values[0..3] {
&mut [Token::LPar,Token::Params(_),Token::RPar] => { (); Token::FnParamsAllowVariadic },
_ => panic!(""), },
125 => match &mut state.values[0..4] {
&mut [Token::LPar,Token::Params(_),Token::Comma,Token::RPar] => { (); Token::FnParamsAllowVariadic },
_ => panic!(""), },
126 => match &mut state.values[0..5] {
&mut [Token::LPar,Token::Params(_),Token::Comma,Token::DotDotDot,Token::RPar] => { (); Token::FnParamsAllowVariadic },
_ => panic!(""), },
127 => match &mut state.values[0] {
Token::Pub => { (); Token::Visibility },
_ => panic!(""), },
128 => { (); Token::Visibility },
129 => match &mut state.values[0] {
Token::IdentOrSelf(ref string) => Token::IdentsOrSelf(vec![string . clone ()]),
_ => panic!(""), },
130 => match &mut state.values[0..3] {
&mut [Token::IdentsOrSelf(ref list),Token::As,Token::Ident(_)] => Token::IdentsOrSelf(list.clone()),
_ => panic!(""), },
131 => match &mut state.values[0..3] {
&mut [Token::IdentsOrSelf(ref list),Token::Comma,Token::IdentOrSelf(ref string)] => Token::IdentsOrSelf({let mut new=(list.clone());
new.push(string.clone()); new}),
_ => panic!(""), },
132 => match &mut state.values[0] {
Token::Ident(ref string) => Token::IdentOrSelf(string.clone()),
_ => panic!(""), },
133 => match &mut state.values[0] {
Token::LittleSelf => Token::IdentOrSelf(String::from("self")),
_ => panic!(""), },
134 => match &mut state.values[0..7] {
&mut [Token::Type,Token::Ident(_),Token::GenericParams(_,_),Token::MaybeWhereClause,Token::Equal,Token::TySum(_),Token::Semicolon] => { (); Token::ItemType },
_ => panic!(""), },
135 => match &mut state.values[0..3] {
&mut [Token::For,Token::QuestionMark,Token::Ident(_)] => { (); Token::ForSized },
_ => panic!(""), },
136 => match &mut state.values[0..3] {
&mut [Token::For,Token::Ident(_),Token::QuestionMark] => { (); Token::ForSized },
_ => panic!(""), },
137 => { (); Token::ForSized },
138 => match &mut state.values[0..10] {
&mut [Token::MaybeUnsafe,Token::Trait,Token::Ident(_),Token::GenericParams(_,_),Token::ForSized,Token::MaybeTyParamBounds,Token::MaybeWhereClause,Token::LBrace,Token::MaybeTraitItems,Token::RBrace] => { (); Token::ItemTrait },
_ => panic!(""), },
139 => match &mut state.values[0] {
Token::TraitItems => { (); Token::MaybeTraitItems },
_ => panic!(""), },
140 => { (); Token::MaybeTraitItems },
141 => match &mut state.values[0] {
Token::TraitItem => { (); Token::TraitItems },
_ => panic!(""), },
142 => match &mut state.values[0..2] {
&mut [Token::TraitItems,Token::TraitItem] => { (); Token::TraitItems },
_ => panic!(""), },
143 => match &mut state.values[0] {
Token::TraitConst => { (); Token::TraitItem },
_ => panic!(""), },
144 => match &mut state.values[0] {
Token::TraitType => { (); Token::TraitItem },
_ => panic!(""), },
145 => match &mut state.values[0] {
Token::TraitMethod => { (); Token::TraitItem },
_ => panic!(""), },
146 => match &mut state.values[0..2] {
&mut [Token::MaybeOuterAttrs(_),Token::ItemMacro(_)] => { (); Token::TraitItem },
_ => panic!(""), },
147 => match &mut state.values[0..6] {
&mut [Token::MaybeOuterAttrs(_),Token::Const,Token::Ident(_),Token::MaybeTyAscription(_),Token::MaybeConstDefault,Token::Semicolon] => { (); Token::TraitConst },
_ => panic!(""), },
148 => match &mut state.values[0..2] {
&mut [Token::Equal,Token::Expr(_)] => { (); Token::MaybeConstDefault },
_ => panic!(""), },
149 => { (); Token::MaybeConstDefault },
150 => match &mut state.values[0..4] {
&mut [Token::MaybeOuterAttrs(_),Token::Type,Token::TyParam(_),Token::Semicolon] => { (); Token::TraitType },
_ => panic!(""), },
151 => match &mut state.values[0] {
Token::Unsafe => { (); Token::MaybeUnsafe },
_ => panic!(""), },
152 => { (); Token::MaybeUnsafe },
153 => match &mut state.values[0..2] {
&mut [Token::DEFAULT,Token::Unsafe] => { (); Token::MaybeDefaultMaybeUnsafe },
_ => panic!(""), },
154 => match &mut state.values[0] {
Token::Unsafe => { (); Token::MaybeDefaultMaybeUnsafe },
_ => panic!(""), },
155 => match &mut state.values[0] {
Token::Unsafe => { (); Token::MaybeDefaultMaybeUnsafe },
_ => panic!(""), },
156 => { (); Token::MaybeDefaultMaybeUnsafe },
157 => match &mut state.values[0] {
Token::TypeMethod => { (); Token::TraitMethod },
_ => panic!(""), },
158 => match &mut state.values[0] {
Token::Method => { (); Token::TraitMethod },
_ => panic!(""), },
159 => match &mut state.values[0..8] {
&mut [Token::MaybeOuterAttrs(_),Token::MaybeUnsafe,Token::FN,Token::Ident(_),Token::GenericParams(_,_),Token::FnDeclWithSelfAllowAnonParams,Token::MaybeWhereClause,Token::Semicolon] => { (); Token::TypeMethod },
_ => panic!(""), },
160 => match &mut state.values[0..9] {
&mut [Token::MaybeOuterAttrs(_),Token::Const,Token::MaybeUnsafe,Token::FN,Token::Ident(_),Token::GenericParams(_,_),Token::FnDeclWithSelfAllowAnonParams,Token::MaybeWhereClause,Token::Semicolon] => { (); Token::TypeMethod },
_ => panic!(""), },
161 => match &mut state.values[0..10] {
&mut [Token::MaybeOuterAttrs(_),Token::MaybeUnsafe,Token::Extern,Token::MaybeAbi,Token::FN,Token::Ident(_),Token::GenericParams(_,_),Token::FnDeclWithSelfAllowAnonParams,Token::MaybeWhereClause,Token::Semicolon] => { (); Token::TypeMethod },
_ => panic!(""), },
162 => match &mut state.values[0..8] {
&mut [Token::MaybeOuterAttrs(_),Token::MaybeUnsafe,Token::FN,Token::Ident(_),Token::GenericParams(_,_),Token::FnDeclWithSelfAllowAnonParams,Token::MaybeWhereClause,Token::InnerAttrsAndBlock(_,_)] => { (); Token::Method },
_ => panic!(""), },
163 => match &mut state.values[0..9] {
&mut [Token::MaybeOuterAttrs(_),Token::Const,Token::MaybeUnsafe,Token::FN,Token::Ident(_),Token::GenericParams(_,_),Token::FnDeclWithSelfAllowAnonParams,Token::MaybeWhereClause,Token::InnerAttrsAndBlock(_,_)] => { (); Token::Method },
_ => panic!(""), },
164 => match &mut state.values[0..10] {
&mut [Token::MaybeOuterAttrs(_),Token::MaybeUnsafe,Token::Extern,Token::MaybeAbi,Token::FN,Token::Ident(_),Token::GenericParams(_,_),Token::FnDeclWithSelfAllowAnonParams,Token::MaybeWhereClause,Token::InnerAttrsAndBlock(_,_)] => { (); Token::Method },
_ => panic!(""), },
165 => match &mut state.values[0..9] {
&mut [Token::AttrsAndVis(_),Token::MaybeDefault,Token::MaybeUnsafe,Token::FN,Token::Ident(ref name),Token::GenericParams(ref lifetimes,ref gp),Token::FnDeclWithSelf(ref has_self,ref has_ref,ref has_mut,ref ot_self,ref params,ref oret),Token::MaybeWhereClause,Token::InnerAttrsAndBlock(ref stmts,ref be)] => Token::ImplMethod(ItemKind::Method(name.clone(),lifetimes.clone(),gp.clone(),* has_self,* has_ref,* has_mut,ot_self.clone(),params.clone(),oret.clone(),stmts.clone(),be.clone())),
_ => panic!(""), },
166 => match &mut state.values[0..10] {
&mut [Token::AttrsAndVis(_),Token::MaybeDefault,Token::Const,Token::MaybeUnsafe,Token::FN,Token::Ident(_),Token::GenericParams(_,_),Token::FnDeclWithSelf(_,_,_,_,_,_),Token::MaybeWhereClause,Token::InnerAttrsAndBlock(_,_)] => Token::ImplMethod(ItemKind::Fixme),
_ => panic!(""), },
167 => match &mut state.values[0..11] {
&mut [Token::AttrsAndVis(_),Token::MaybeDefault,Token::MaybeUnsafe,Token::Extern,Token::MaybeAbi,Token::FN,Token::Ident(_),Token::GenericParams(_,_),Token::FnDeclWithSelf(_,_,_,_,_,_),Token::MaybeWhereClause,Token::InnerAttrsAndBlock(_,_)] => Token::ImplMethod(ItemKind::Fixme),
_ => panic!(""), },
168 => match &mut state.values[0..9] {
&mut [Token::MaybeDefaultMaybeUnsafe,Token::Impl,Token::GenericParams(ref lifetimes,ref gp),Token::TyPrimSum(ref t),Token::MaybeWhereClause,Token::LBrace,Token::MaybeInnerAttrs,Token::MaybeImplItems(ref items),Token::RBrace] => Token::ItemImpl(ItemKind::Impl(lifetimes.clone(),gp.clone(),None,t.clone(),items.clone())),
_ => panic!(""), },
169 => match &mut state.values[0..11] {
&mut [Token::MaybeDefaultMaybeUnsafe,Token::Impl,Token::GenericParams(_,_),Token::LPar,Token::Ty(_),Token::RPar,Token::MaybeWhereClause,Token::LBrace,Token::MaybeInnerAttrs,Token::MaybeImplItems(_),Token::RBrace] => Token::ItemImpl(ItemKind::Fixme),
_ => panic!(""), },
170 => match &mut state.values[0..11] {
&mut [Token::MaybeDefaultMaybeUnsafe,Token::Impl,Token::GenericParams(ref lifetimes,ref gp),Token::TraitRef(ref path),Token::For,Token::TySum(ref t),Token::MaybeWhereClause,Token::LBrace,Token::MaybeInnerAttrs,Token::MaybeImplItems(ref items),Token::RBrace] => Token::ItemImpl(ItemKind::Impl(lifetimes.clone(),gp.clone(),Some(path.clone()),t.clone(),items.clone())),
_ => panic!(""), },
171 => match &mut state.values[0..12] {
&mut [Token::MaybeDefaultMaybeUnsafe,Token::Impl,Token::GenericParams(_,_),Token::Bang,Token::TraitRef(_),Token::For,Token::TySum(_),Token::MaybeWhereClause,Token::LBrace,Token::MaybeInnerAttrs,Token::MaybeImplItems(_),Token::RBrace] => Token::ItemImpl(ItemKind::Fixme),
_ => panic!(""), },
172 => match &mut state.values[0..8] {
&mut [Token::MaybeDefaultMaybeUnsafe,Token::Impl,Token::GenericParams(_,_),Token::TraitRef(_),Token::For,Token::DotDot,Token::LBrace,Token::RBrace] => Token::ItemImpl(ItemKind::Fixme),
_ => panic!(""), },
173 => match &mut state.values[0..9] {
&mut [Token::MaybeDefaultMaybeUnsafe,Token::Impl,Token::GenericParams(_,_),Token::Bang,Token::TraitRef(_),Token::For,Token::DotDot,Token::LBrace,Token::RBrace] => Token::ItemImpl(ItemKind::Fixme),
_ => panic!(""), },
174 => match &mut state.values[0] {
Token::ImplItems(ref items) => Token::MaybeImplItems(items.clone()),
_ => panic!(""), },
175 => Token::MaybeImplItems(vec![]),
176 => match &mut state.values[0] {
Token::ImplItem(ref item) => Token::ImplItems(vec![item . clone ()]),
_ => panic!(""), },
177 => match &mut state.values[0..2] {
&mut [Token::ImplItem(ref item),Token::ImplItems(ref list)] => Token::ImplItems({let mut new=vec![item . clone ()];
new.extend(list.iter().map(|x|(x.clone()))); new}),
_ => panic!(""), },
178 => match &mut state.values[0] {
Token::ImplMethod(ref item) => Token::ImplItem(item.clone()),
_ => panic!(""), },
179 => match &mut state.values[0..2] {
&mut [Token::AttrsAndVis(_),Token::ItemMacro(_)] => Token::ImplItem(ItemKind::Fixme),
_ => panic!(""), },
180 => match &mut state.values[0] {
Token::ImplConst => Token::ImplItem(ItemKind::Fixme),
_ => panic!(""), },
181 => match &mut state.values[0] {
Token::ImplType => Token::ImplItem(ItemKind::Fixme),
_ => panic!(""), },
182 => match &mut state.values[0] {
Token::DEFAULT => { (); Token::MaybeDefault },
_ => panic!(""), },
183 => { (); Token::MaybeDefault },
184 => match &mut state.values[0..3] {
&mut [Token::AttrsAndVis(_),Token::MaybeDefault,Token::ItemConst] => { (); Token::ImplConst },
_ => panic!(""), },
185 => match &mut state.values[0..8] {
&mut [Token::AttrsAndVis(_),Token::MaybeDefault,Token::Type,Token::Ident(_),Token::GenericParams(_,_),Token::Equal,Token::TySum(_),Token::Semicolon] => { (); Token::ImplType },
_ => panic!(""), },
186 => match &mut state.values[0..6] {
&mut [Token::FN,Token::Ident(ref name),Token::GenericParams(ref lives,ref gp),Token::FnDecl(ref params,ref rt),Token::MaybeWhereClause,Token::InnerAttrsAndBlock(ref block_stmts,ref block_expr)] => Token::ItemFn((ItemKind::FN(name.clone(),lives.clone(),gp.clone(),params.clone(),rt.clone(),block_stmts.clone(),block_expr.clone()))),
_ => panic!(""), },
187 => match &mut state.values[0..7] {
&mut [Token::Const,Token::FN,Token::Ident(ref name),Token::GenericParams(ref lives,ref gp),Token::FnDecl(ref params,ref rt),Token::MaybeWhereClause,Token::InnerAttrsAndBlock(ref block_stmts,ref block_expr)] => Token::ItemFn((ItemKind::FN(name.clone(),lives.clone(),gp.clone(),params.clone(),rt.clone(),block_stmts.clone(),block_expr.clone()))),
_ => panic!(""), },
188 => match &mut state.values[0..7] {
&mut [Token::Unsafe,Token::FN,Token::Ident(_),Token::GenericParams(_,_),Token::FnDecl(_,_),Token::MaybeWhereClause,Token::InnerAttrsAndBlock(_,_)] => { (); Token::ItemUnsafeFn },
_ => panic!(""), },
189 => match &mut state.values[0..8] {
&mut [Token::Const,Token::Unsafe,Token::FN,Token::Ident(_),Token::GenericParams(_,_),Token::FnDecl(_,_),Token::MaybeWhereClause,Token::InnerAttrsAndBlock(_,_)] => { (); Token::ItemUnsafeFn },
_ => panic!(""), },
190 => match &mut state.values[0..9] {
&mut [Token::Unsafe,Token::Extern,Token::MaybeAbi,Token::FN,Token::Ident(_),Token::GenericParams(_,_),Token::FnDecl(_,_),Token::MaybeWhereClause,Token::InnerAttrsAndBlock(_,_)] => { (); Token::ItemUnsafeFn },
_ => panic!(""), },
191 => match &mut state.values[0..2] {
&mut [Token::FnParams(ref params),Token::RetTy(ref ot)] => { let (x0,x1)=(params.clone(),ot.clone()); Token::FnDecl(x0,x1) },
_ => panic!(""), },
192 => match &mut state.values[0..2] {
&mut [Token::FnParamsWithSelf(ref has_self,ref has_ref,ref has_mut,ref ot_self,ref params),Token::RetTy(ref oret)] => { let (x0,x1,x2,x3,x4,x5)=(* has_self,* has_ref,* has_mut,ot_self.clone(),params.clone(),oret.clone()); Token::FnDeclWithSelf(x0,x1,x2,x3,x4,x5) },
_ => panic!(""), },
193 => match &mut state.values[0..2] {
&mut [Token::FnAnonParamsWithSelf,Token::RetTy(_)] => { (); Token::FnDeclWithSelfAllowAnonParams },
_ => panic!(""), },
194 => match &mut state.values[0..3] {
&mut [Token::LPar,Token::MaybeParams(ref params),Token::RPar] => Token::FnParams(params.clone()),
_ => panic!(""), },
195 => match &mut state.values[0..4] {
&mut [Token::LPar,Token::AnonParam,Token::AnonParamsAllowVariadicTail,Token::RPar] => { (); Token::FnAnonParams },
_ => panic!(""), },
196 => match &mut state.values[0..2] {
&mut [Token::LPar,Token::RPar] => { (); Token::FnAnonParams },
_ => panic!(""), },
197 => match &mut state.values[0..6] {
&mut [Token::LPar,Token::MaybeMut(ref ismut),Token::LittleSelf,Token::MaybeTyAscription(ref ot),Token::MaybeCommaParams(ref params),Token::RPar] => { let (x0,x1,x2,x3,x4)=(true,false,* ismut,ot.clone(),params.clone()); Token::FnParamsWithSelf(x0,x1,x2,x3,x4) },
_ => panic!(""), },
198 => match &mut state.values[0..7] {
&mut [Token::LPar,Token::Ampersand,Token::MaybeMut(ref ismut),Token::LittleSelf,Token::MaybeTyAscription(ref ot),Token::MaybeCommaParams(ref params),Token::RPar] => { let (x0,x1,x2,x3,x4)=(true,true,* ismut,ot.clone(),params.clone()); Token::FnParamsWithSelf(x0,x1,x2,x3,x4) },
_ => panic!(""), },
199 => match &mut state.values[0..8] {
&mut [Token::LPar,Token::Ampersand,Token::Lifetime(_),Token::MaybeMut(ref ismut),Token::LittleSelf,Token::MaybeTyAscription(ref ot),Token::MaybeCommaParams(ref params),Token::RPar] => { let (x0,x1,x2,x3,x4)=(true,true,* ismut,ot.clone(),params.clone()); Token::FnParamsWithSelf(x0,x1,x2,x3,x4) },
_ => panic!(""), },
200 => match &mut state.values[0..3] {
&mut [Token::LPar,Token::MaybeParams(ref params),Token::RPar] => { let (x0,x1,x2,x3,x4)=(false,false,false,None,params.clone()); Token::FnParamsWithSelf(x0,x1,x2,x3,x4) },
_ => panic!(""), },
201 => match &mut state.values[0..6] {
&mut [Token::LPar,Token::MaybeMut(_),Token::LittleSelf,Token::MaybeTyAscription(_),Token::MaybeCommaAnonParams,Token::RPar] => { (); Token::FnAnonParamsWithSelf },
_ => panic!(""), },
202 => match &mut state.values[0..7] {
&mut [Token::LPar,Token::Ampersand,Token::MaybeMut(_),Token::LittleSelf,Token::MaybeTyAscription(_),Token::MaybeCommaAnonParams,Token::RPar] => { (); Token::FnAnonParamsWithSelf },
_ => panic!(""), },
203 => match &mut state.values[0..8] {
&mut [Token::LPar,Token::Ampersand,Token::Lifetime(_),Token::MaybeMut(_),Token::LittleSelf,Token::MaybeTyAscription(_),Token::MaybeCommaAnonParams,Token::RPar] => { (); Token::FnAnonParamsWithSelf },
_ => panic!(""), },
204 => match &mut state.values[0..3] {
&mut [Token::LPar,Token::MaybeAnonParams,Token::RPar] => { (); Token::FnAnonParamsWithSelf },
_ => panic!(""), },
205 => match &mut state.values[0] {
Token::Params(ref params) => Token::MaybeParams(params.clone()),
_ => panic!(""), },
206 => match &mut state.values[0..2] {
&mut [Token::Params(ref params),Token::Comma] => Token::MaybeParams(params.clone()),
_ => panic!(""), },
207 => Token::MaybeParams(vec![]),
208 => match &mut state.values[0] {
Token::Param(ref pattern,ref t) => Token::Params(vec![(pattern . clone () , t . clone ())]),
_ => panic!(""), },
209 => match &mut state.values[0..3] {
&mut [Token::Params(ref list),Token::Comma,Token::Param(ref pattern,ref t)] => Token::Params({let mut new=(list.clone());
new.push((pattern.clone(),t.clone())); new}),
_ => panic!(""), },
210 => match &mut state.values[0..3] {
&mut [Token::Pat(ref pattern),Token::Colon,Token::TySum(ref t)] => { let (x0,x1)=(pattern.clone(),t.clone()); Token::Param(x0,x1) },
_ => panic!(""), },
211 => match &mut state.values[0] {
Token::InferrableParam(ref pattern,ref ot) => Token::InferrableParams((vec![(pattern . clone () , ot . clone ())])),
_ => panic!(""), },
212 => match &mut state.values[0..3] {
&mut [Token::InferrableParams(ref params),Token::Comma,Token::InferrableParam(ref pattern,ref ot)] => Token::InferrableParams({let mut new=(params.clone());
new.push((pattern.clone(),ot.clone())); new}),
_ => panic!(""), },
213 => match &mut state.values[0..2] {
&mut [Token::Pat(ref pat),Token::MaybeTyAscription(ref ot)] => { let (x0,x1)=(pat.clone(),ot.clone()); Token::InferrableParam(x0,x1) },
_ => panic!(""), },
214 => match &mut state.values[0] {
Token::Comma => Token::MaybeCommaParams(vec![]),
_ => panic!(""), },
215 => match &mut state.values[0..2] {
&mut [Token::Comma,Token::Params(ref params)] => Token::MaybeCommaParams(params.clone()),
_ => panic!(""), },
216 => match &mut state.values[0..3] {
&mut [Token::Comma,Token::Params(ref params),Token::Comma] => Token::MaybeCommaParams(params.clone()),
_ => panic!(""), },
217 => Token::MaybeCommaParams(vec![]),
218 => match &mut state.values[0] {
Token::Comma => { (); Token::MaybeCommaAnonParams },
_ => panic!(""), },
219 => match &mut state.values[0..2] {
&mut [Token::Comma,Token::AnonParams] => { (); Token::MaybeCommaAnonParams },
_ => panic!(""), },
220 => match &mut state.values[0..3] {
&mut [Token::Comma,Token::AnonParams,Token::Comma] => { (); Token::MaybeCommaAnonParams },
_ => panic!(""), },
221 => { (); Token::MaybeCommaAnonParams },
222 => match &mut state.values[0] {
Token::AnonParams => { (); Token::MaybeAnonParams },
_ => panic!(""), },
223 => match &mut state.values[0..2] {
&mut [Token::AnonParams,Token::Comma] => { (); Token::MaybeAnonParams },
_ => panic!(""), },
224 => { (); Token::MaybeAnonParams },
225 => match &mut state.values[0] {
Token::AnonParam => { (); Token::AnonParams },
_ => panic!(""), },
226 => match &mut state.values[0..3] {
&mut [Token::AnonParams,Token::Comma,Token::AnonParam] => { (); Token::AnonParams },
_ => panic!(""), },
227 => match &mut state.values[0..3] {
&mut [Token::NamedArg,Token::Colon,Token::Ty(_)] => { (); Token::AnonParam },
_ => panic!(""), },
228 => match &mut state.values[0] {
Token::Ty(_) => { (); Token::AnonParam },
_ => panic!(""), },
229 => match &mut state.values[0..2] {
&mut [Token::Comma,Token::DotDotDot] => { (); Token::AnonParamsAllowVariadicTail },
_ => panic!(""), },
230 => match &mut state.values[0..3] {
&mut [Token::Comma,Token::AnonParam,Token::AnonParamsAllowVariadicTail] => { (); Token::AnonParamsAllowVariadicTail },
_ => panic!(""), },
231 => { (); Token::AnonParamsAllowVariadicTail },
232 => match &mut state.values[0] {
Token::Ident(_) => { (); Token::NamedArg },
_ => panic!(""), },
233 => match &mut state.values[0] {
Token::Underscore => { (); Token::NamedArg },
_ => panic!(""), },
234 => match &mut state.values[0..2] {
&mut [Token::Ampersand,Token::Ident(_)] => { (); Token::NamedArg },
_ => panic!(""), },
235 => match &mut state.values[0..2] {
&mut [Token::Ampersand,Token::Underscore] => { (); Token::NamedArg },
_ => panic!(""), },
236 => match &mut state.values[0..2] {
&mut [Token::AndAnd,Token::Ident(_)] => { (); Token::NamedArg },
_ => panic!(""), },
237 => match &mut state.values[0..2] {
&mut [Token::AndAnd,Token::Underscore] => { (); Token::NamedArg },
_ => panic!(""), },
238 => match &mut state.values[0..2] {
&mut [Token::Mut,Token::Ident(_)] => { (); Token::NamedArg },
_ => panic!(""), },
239 => match &mut state.values[0..2] {
&mut [Token::RArrow,Token::Bang] => Token::RetTy(Some(TyKind::Fixme)),
_ => panic!(""), },
240 => match &mut state.values[0..2] {
&mut [Token::RArrow,Token::Ty(ref t)] => Token::RetTy(Some(t.clone())),
_ => panic!(""), },
241 => Token::RetTy(None),
242 => match &mut state.values[0..3] {
&mut [Token::LT,Token::GT,Token::MaybeSpace] => { let (x0,x1)=(vec![],vec![]); Token::GenericParams(x0,x1) },
_ => panic!(""), },
243 => match &mut state.values[0..4] {
&mut [Token::LT,Token::Lifetimes(ref lives),Token::GT,Token::MaybeSpace] => { let (x0,x1)=(lives.clone(),vec![]); Token::GenericParams(x0,x1) },
_ => panic!(""), },
244 => match &mut state.values[0..5] {
&mut [Token::LT,Token::Lifetimes(ref lives),Token::Comma,Token::GT,Token::MaybeSpace] => { let (x0,x1)=(lives.clone(),vec![]); Token::GenericParams(x0,x1) },
_ => panic!(""), },
245 => match &mut state.values[0..6] {
&mut [Token::LT,Token::Lifetimes(ref lives),Token::Comma,Token::TyParams(ref params),Token::GT,Token::MaybeSpace] => { let (x0,x1)=(lives.clone(),params.clone()); Token::GenericParams(x0,x1) },
_ => panic!(""), },
246 => match &mut state.values[0..7] {
&mut [Token::LT,Token::Lifetimes(ref lives),Token::Comma,Token::TyParams(ref params),Token::Comma,Token::GT,Token::MaybeSpace] => { let (x0,x1)=(lives.clone(),params.clone()); Token::GenericParams(x0,x1) },
_ => panic!(""), },
247 => match &mut state.values[0..4] {
&mut [Token::LT,Token::TyParams(ref params),Token::GT,Token::MaybeSpace] => { let (x0,x1)=(vec![],params.clone()); Token::GenericParams(x0,x1) },
_ => panic!(""), },
248 => match &mut state.values[0..5] {
&mut [Token::LT,Token::TyParams(ref params),Token::Comma,Token::GT,Token::MaybeSpace] => { let (x0,x1)=(vec![],params.clone()); Token::GenericParams(x0,x1) },
_ => panic!(""), },
249 => { let (x0,x1)=(vec![],vec![]); Token::GenericParams(x0,x1) },
250 => { (); Token::MaybeWhereClause },
251 => match &mut state.values[0] {
Token::WhereClause => { (); Token::MaybeWhereClause },
_ => panic!(""), },
252 => match &mut state.values[0..2] {
&mut [Token::Where,Token::WherePredicates] => { (); Token::WhereClause },
_ => panic!(""), },
253 => match &mut state.values[0..3] {
&mut [Token::Where,Token::WherePredicates,Token::Comma] => { (); Token::WhereClause },
_ => panic!(""), },
254 => match &mut state.values[0] {
Token::WherePredicate => { (); Token::WherePredicates },
_ => panic!(""), },
255 => match &mut state.values[0..3] {
&mut [Token::WherePredicates,Token::Comma,Token::WherePredicate] => { (); Token::WherePredicates },
_ => panic!(""), },
256 => match &mut state.values[0..4] {
&mut [Token::MaybeForLifetimes,Token::Lifetime(_),Token::Colon,Token::Bounds] => { (); Token::WherePredicate },
_ => panic!(""), },
257 => match &mut state.values[0..4] {
&mut [Token::MaybeForLifetimes,Token::Ty(_),Token::Colon,Token::TyParamBounds] => { (); Token::WherePredicate },
_ => panic!(""), },
258 => match &mut state.values[0..4] {
&mut [Token::For,Token::LT,Token::Lifetimes(_),Token::GT] => { (); Token::MaybeForLifetimes },
_ => panic!(""), },
259 => { (); Token::MaybeForLifetimes },
260 => match &mut state.values[0] {
Token::TyParam(ref param) => Token::TyParams(vec![param . clone ()]),
_ => panic!(""), },
261 => match &mut state.values[0..3] {
&mut [Token::TyParams(ref list),Token::Comma,Token::TyParam(ref param)] => Token::TyParams({let mut new=(list.clone());
new.push(param.clone()); new}),
_ => panic!(""), },
262 => match &mut state.values[0] {
Token::Ident(ref string) => Token::PathNoTypesAllowed(PathNKind::Ident(string.clone())),
_ => panic!(""), },
263 => match &mut state.values[0..2] {
&mut [Token::ModSep,Token::Ident(ref string)] => Token::PathNoTypesAllowed(PathNKind::AbsoluteIdent(string.clone())),
_ => panic!(""), },
264 => match &mut state.values[0] {
Token::LittleSelf => Token::PathNoTypesAllowed(PathNKind::FromSelf),
_ => panic!(""), },
265 => match &mut state.values[0..2] {
&mut [Token::ModSep,Token::LittleSelf] => Token::PathNoTypesAllowed(PathNKind::AbsoluteSelf),
_ => panic!(""), },
266 => match &mut state.values[0] {
Token::Super => Token::PathNoTypesAllowed(PathNKind::Super),
_ => panic!(""), },
267 => match &mut state.values[0..2] {
&mut [Token::ModSep,Token::Super] => Token::PathNoTypesAllowed(PathNKind::AbsoluteSuper),
_ => panic!(""), },
268 => match &mut state.values[0..3] {
&mut [Token::PathNoTypesAllowed(ref path),Token::ModSep,Token::Ident(ref string)] => Token::PathNoTypesAllowed(PathNKind::Step(Rc::new(path.clone()),string.clone())),
_ => panic!(""), },
269 => match &mut state.values[0] {
Token::Ident(ref string) => Token::PathGenericArgsWithoutColons(PathWKind::Ident(string.clone())),
_ => panic!(""), },
270 => match &mut state.values[0..2] {
&mut [Token::Ident(ref string),Token::GenericArgs(ref gens)] => Token::PathGenericArgsWithoutColons(PathWKind::IdentGeneric(string.clone(),gens.clone())),
_ => panic!(""), },
271 => match &mut state.values[0..5] {
&mut [Token::Ident(ref string),Token::LPar,Token::MaybeTySums(ref list),Token::RPar,ref mut ty @ Token::RetTy(_)] => Token::PathGenericArgsWithoutColons(PathWKind::Function(string.clone(),list.clone(),Rc::new(ty.clone()))),
_ => panic!(""), },
272 => match &mut state.values[0..3] {
&mut [Token::PathGenericArgsWithoutColons(ref path),Token::ModSep,Token::Ident(ref string)] => Token::PathGenericArgsWithoutColons(PathWKind::StepIdent(Rc::new(path.clone()),string.clone())),
_ => panic!(""), },
273 => match &mut state.values[0..4] {
&mut [Token::PathGenericArgsWithoutColons(ref path),Token::ModSep,Token::Ident(ref string),Token::GenericArgs(ref gens)] => Token::PathGenericArgsWithoutColons(PathWKind::StepIdentGeneric(Rc::new(path.clone()),string.clone(),gens.clone())),
_ => panic!(""), },
274 => match &mut state.values[0..7] {
&mut [Token::PathGenericArgsWithoutColons(ref path),Token::ModSep,Token::Ident(ref string),Token::LPar,Token::MaybeTySums(ref list),Token::RPar,ref mut ty @ Token::RetTy(_)] => Token::PathGenericArgsWithoutColons(PathWKind::StepFunction(Rc::new(path.clone()),string.clone(),list.clone(),Rc::new(ty.clone()))),
_ => panic!(""), },
275 => match &mut state.values[0..5] {
&mut [Token::LT,Token::MaybeSpace,Token::GenericValues(ref list),Token::GT,Token::MaybeSpace] => Token::GenericArgs(list.clone()),
_ => panic!(""), },
276 => match &mut state.values[0..5] {
&mut [Token::LT,Token::MaybeSpace,Token::GenericValues(ref list),Token::GE,Token::MaybeSpace] => Token::GenericArgs(list.clone()),
_ => panic!(""), },
277 => match &mut state.values[0] {
Token::MaybeTySumsAndOrBindings(ref list) => Token::GenericValues(list.clone()),
_ => panic!(""), },
278 => match &mut state.values[0] {
Token::TySums(ref list) => Token::MaybeTySumsAndOrBindings(list.clone()),
_ => panic!(""), },
279 => match &mut state.values[0..2] {
&mut [Token::TySums(ref list),Token::Comma] => Token::MaybeTySumsAndOrBindings(list.clone()),
_ => panic!(""), },
280 => match &mut state.values[0..3] {
&mut [Token::TySums(ref list),Token::Comma,Token::Bindings] => Token::MaybeTySumsAndOrBindings(list.clone()),
_ => panic!(""), },
281 => match &mut state.values[0] {
Token::Bindings => Token::MaybeTySumsAndOrBindings(vec![]),
_ => panic!(""), },
282 => match &mut state.values[0..2] {
&mut [Token::Bindings,Token::Comma] => Token::MaybeTySumsAndOrBindings(vec![]),
_ => panic!(""), },
283 => Token::MaybeTySumsAndOrBindings(vec![]),
284 => match &mut state.values[0..2] {
&mut [Token::Comma,Token::Bindings] => { (); Token::MaybeBindings },
_ => panic!(""), },
285 => { (); Token::MaybeBindings },
286 => match &mut state.values[0] {
Token::Underscore => Token::Pat(PatKind::Underscore),
_ => panic!(""), },
287 => match &mut state.values[0..2] {
&mut [Token::Ampersand,Token::Pat(ref kind)] => Token::Pat(PatKind::Ref(Rc::new(kind.clone()))),
_ => panic!(""), },
288 => match &mut state.values[0..3] {
&mut [Token::Ampersand,Token::Mut,Token::Pat(ref kind)] => Token::Pat(PatKind::RefMut(Rc::new(kind.clone()))),
_ => panic!(""), },
289 => match &mut state.values[0..3] {
&mut [Token::AndAnd,Token::Mut,Token::Pat(ref kind)] => Token::Pat(PatKind::Ref(Rc::new(PatKind::RefMut(Rc::new(kind.clone()))))),
_ => panic!(""), },
290 => match &mut state.values[0..2] {
&mut [Token::LPar,Token::RPar] => Token::Pat(PatKind::Void),
_ => panic!(""), },
291 => match &mut state.values[0..3] {
&mut [Token::LPar,Token::PatTup(ref patterns),Token::RPar] => Token::Pat(PatKind::Tuple(patterns.clone())),
_ => panic!(""), },
292 => match &mut state.values[0..3] {
&mut [Token::LBracket,Token::PatVec,Token::RBracket] => Token::Pat(PatKind::Fixme),
_ => panic!(""), },
293 => match &mut state.values[0] {
Token::LitOrPath(ref path) => Token::Pat(PatKind::Path(path.clone())),
_ => panic!(""), },
294 => match &mut state.values[0..3] {
&mut [Token::LitOrPath(_),Token::DotDotDot,Token::LitOrPath(_)] => Token::Pat(PatKind::Fixme),
_ => panic!(""), },
295 => match &mut state.values[0..4] {
&mut [Token::PathExpr(_),Token::LBrace,Token::PatStruct,Token::RBrace] => Token::Pat(PatKind::Fixme),
_ => panic!(""), },
296 => match &mut state.values[0..3] {
&mut [ref mut e @ Token::PathExpr(_),Token::LPar,Token::RPar] => Token::Pat(PatKind::EnumEmpty(Rc::new(e.clone()))),
_ => panic!(""), },
297 => match &mut state.values[0..4] {
&mut [ref mut e @ Token::PathExpr(_),Token::LPar,Token::PatTup(ref patterns),Token::RPar] => Token::Pat(PatKind::Enum(Rc::new(e.clone()),patterns.clone())),
_ => panic!(""), },
298 => match &mut state.values[0..4] {
&mut [Token::PathExpr(_),Token::Bang,Token::MaybeIdent,Token::DelimitedTokenTrees(_)] => Token::Pat(PatKind::Fixme),
_ => panic!(""), },
299 => match &mut state.values[0..2] {
&mut [Token::BindingMode(ref bind),Token::Ident(ref string)] => Token::Pat(PatKind::BindedIdent(bind.clone(),string.clone())),
_ => panic!(""), },
300 => match &mut state.values[0..3] {
&mut [Token::Ident(ref name),Token::At,Token::Pat(ref kind)] => Token::Pat(PatKind::Identifier(name.clone(),Rc::new(kind.clone()))),
_ => panic!(""), },
301 => match &mut state.values[0..4] {
&mut [Token::BindingMode(_),Token::Ident(_),Token::At,Token::Pat(_)] => Token::Pat(PatKind::Fixme),
_ => panic!(""), },
302 => match &mut state.values[0..2] {
&mut [Token::BOX,Token::Pat(_)] => Token::Pat(PatKind::Fixme),
_ => panic!(""), },
303 => match &mut state.values[0..6] {
&mut [Token::LT,Token::TySum(_),Token::MaybeAsTraitRef,Token::GT,Token::ModSep,Token::Ident(_)] => Token::Pat(PatKind::Fixme),
_ => panic!(""), },
304 => match &mut state.values[0] {
Token::Pat(ref kind) => Token::PatsOr(kind.clone()),
_ => panic!(""), },
305 => match &mut state.values[0..3] {
&mut [Token::PatsOr(ref kind),Token::Vertical,Token::Pat(_)] => Token::PatsOr(kind.clone()),
_ => panic!(""), },
306 => match &mut state.values[0] {
Token::Ref => Token::BindingMode(BindKind::Ref),
_ => panic!(""), },
307 => match &mut state.values[0..2] {
&mut [Token::Ref,Token::Mut] => Token::BindingMode(BindKind::RefMut),
_ => panic!(""), },
308 => match &mut state.values[0] {
Token::Mut => Token::BindingMode(BindKind::Mut),
_ => panic!(""), },
309 => match &mut state.values[0] {
Token::PathExpr(ref path) => Token::LitOrPath(path.clone()),
_ => panic!(""), },
310 => match &mut state.values[0] {
Token::Lit(ref token) => Token::LitOrPath(PathKind::Literal(token.clone())),
_ => panic!(""), },
311 => match &mut state.values[0..2] {
&mut [Token::Minus,Token::Lit(_)] => Token::LitOrPath(PathKind::Fixme),
_ => panic!(""), },
312 => match &mut state.values[0] {
Token::Ident(_) => { (); Token::PatField },
_ => panic!(""), },
313 => match &mut state.values[0..2] {
&mut [Token::BindingMode(_),Token::Ident(_)] => { (); Token::PatField },
_ => panic!(""), },
314 => match &mut state.values[0..2] {
&mut [Token::BOX,Token::Ident(_)] => { (); Token::PatField },
_ => panic!(""), },
315 => match &mut state.values[0..3] {
&mut [Token::BOX,Token::BindingMode(_),Token::Ident(_)] => { (); Token::PatField },
_ => panic!(""), },
316 => match &mut state.values[0..3] {
&mut [Token::Ident(_),Token::Colon,Token::Pat(_)] => { (); Token::PatField },
_ => panic!(""), },
317 => match &mut state.values[0..4] {
&mut [Token::BindingMode(_),Token::Ident(_),Token::Colon,Token::Pat(_)] => { (); Token::PatField },
_ => panic!(""), },
318 => match &mut state.values[0..3] {
&mut [Token::LitInteger(_),Token::Colon,Token::Pat(_)] => { (); Token::PatField },
_ => panic!(""), },
319 => match &mut state.values[0] {
Token::PatField => { (); Token::PatFields },
_ => panic!(""), },
320 => match &mut state.values[0..3] {
&mut [Token::PatFields,Token::Comma,Token::PatField] => { (); Token::PatFields },
_ => panic!(""), },
321 => match &mut state.values[0] {
Token::PatFields => { (); Token::PatStruct },
_ => panic!(""), },
322 => match &mut state.values[0..2] {
&mut [Token::PatFields,Token::Comma] => { (); Token::PatStruct },
_ => panic!(""), },
323 => match &mut state.values[0..3] {
&mut [Token::PatFields,Token::Comma,Token::DotDot] => { (); Token::PatStruct },
_ => panic!(""), },
324 => match &mut state.values[0] {
Token::DotDot => { (); Token::PatStruct },
_ => panic!(""), },
325 => { (); Token::PatStruct },
326 => match &mut state.values[0] {
Token::PatTupElts(ref elements) => Token::PatTup(elements.clone()),
_ => panic!(""), },
327 => match &mut state.values[0..2] {
&mut [Token::PatTupElts(ref elements),Token::Comma] => Token::PatTup(elements.clone()),
_ => panic!(""), },
328 => match &mut state.values[0..2] {
&mut [Token::PatTupElts(ref elements),Token::DotDot] => Token::PatTup(vec![]),
_ => panic!(""), },
329 => match &mut state.values[0..3] {
&mut [Token::PatTupElts(ref elements),Token::Comma,Token::DotDot] => Token::PatTup(vec![]),
_ => panic!(""), },
330 => match &mut state.values[0..4] {
&mut [Token::PatTupElts(ref elements),Token::DotDot,Token::Comma,Token::PatTupElts(_)] => Token::PatTup(vec![]),
_ => panic!(""), },
331 => match &mut state.values[0..5] {
&mut [Token::PatTupElts(ref elements),Token::DotDot,Token::Comma,Token::PatTupElts(_),Token::Comma] => Token::PatTup(vec![]),
_ => panic!(""), },
332 => match &mut state.values[0..5] {
&mut [Token::PatTupElts(ref elements),Token::Comma,Token::DotDot,Token::Comma,Token::PatTupElts(_)] => Token::PatTup(vec![]),
_ => panic!(""), },
333 => match &mut state.values[0..6] {
&mut [Token::PatTupElts(ref elements),Token::Comma,Token::DotDot,Token::Comma,Token::PatTupElts(_),Token::Comma] => Token::PatTup(vec![]),
_ => panic!(""), },
334 => match &mut state.values[0..3] {
&mut [Token::DotDot,Token::Comma,Token::PatTupElts(_)] => Token::PatTup(vec![]),
_ => panic!(""), },
335 => match &mut state.values[0..4] {
&mut [Token::DotDot,Token::Comma,Token::PatTupElts(_),Token::Comma] => Token::PatTup(vec![]),
_ => panic!(""), },
336 => match &mut state.values[0] {
Token::DotDot => Token::PatTup(vec![]),
_ => panic!(""), },
337 => match &mut state.values[0] {
Token::Pat(ref pattern) => Token::PatTupElts(vec![pattern . clone ()]),
_ => panic!(""), },
338 => match &mut state.values[0..3] {
&mut [Token::PatTupElts(ref elements),Token::Comma,Token::Pat(ref pattern)] => Token::PatTupElts({let mut new=(elements.clone());
new.push(pattern.clone()); new}),
_ => panic!(""), },
339 => match &mut state.values[0] {
Token::PatVecElts => { (); Token::PatVec },
_ => panic!(""), },
340 => match &mut state.values[0..2] {
&mut [Token::PatVecElts,Token::Comma] => { (); Token::PatVec },
_ => panic!(""), },
341 => match &mut state.values[0..2] {
&mut [Token::PatVecElts,Token::DotDot] => { (); Token::PatVec },
_ => panic!(""), },
342 => match &mut state.values[0..3] {
&mut [Token::PatVecElts,Token::Comma,Token::DotDot] => { (); Token::PatVec },
_ => panic!(""), },
343 => match &mut state.values[0..4] {
&mut [Token::PatVecElts,Token::DotDot,Token::Comma,Token::PatVecElts] => { (); Token::PatVec },
_ => panic!(""), },
344 => match &mut state.values[0..5] {
&mut [Token::PatVecElts,Token::DotDot,Token::Comma,Token::PatVecElts,Token::Comma] => { (); Token::PatVec },
_ => panic!(""), },
345 => match &mut state.values[0..5] {
&mut [Token::PatVecElts,Token::Comma,Token::DotDot,Token::Comma,Token::PatVecElts] => { (); Token::PatVec },
_ => panic!(""), },
346 => match &mut state.values[0..6] {
&mut [Token::PatVecElts,Token::Comma,Token::DotDot,Token::Comma,Token::PatVecElts,Token::Comma] => { (); Token::PatVec },
_ => panic!(""), },
347 => match &mut state.values[0..3] {
&mut [Token::DotDot,Token::Comma,Token::PatVecElts] => { (); Token::PatVec },
_ => panic!(""), },
348 => match &mut state.values[0..4] {
&mut [Token::DotDot,Token::Comma,Token::PatVecElts,Token::Comma] => { (); Token::PatVec },
_ => panic!(""), },
349 => match &mut state.values[0] {
Token::DotDot => { (); Token::PatVec },
_ => panic!(""), },
350 => { (); Token::PatVec },
351 => match &mut state.values[0] {
Token::Pat(_) => { (); Token::PatVecElts },
_ => panic!(""), },
352 => match &mut state.values[0..3] {
&mut [Token::PatVecElts,Token::Comma,Token::Pat(_)] => { (); Token::PatVecElts },
_ => panic!(""), },
353 => match &mut state.values[0] {
Token::TyPrim(ref kind) => Token::Ty(kind.clone()),
_ => panic!(""), },
354 => match &mut state.values[0] {
Token::TyClosure => Token::Ty(TyKind::Fixme),
_ => panic!(""), },
355 => match &mut state.values[0..6] {
&mut [Token::LT,Token::TySum(_),Token::MaybeAsTraitRef,Token::GT,Token::ModSep,Token::Ident(_)] => Token::Ty(TyKind::Fixme),
_ => panic!(""), },
356 => match &mut state.values[0..3] {
&mut [Token::LPar,Token::TySums(ref list),Token::RPar] => Token::Ty(TyKind::Tuple(list.clone())),
_ => panic!(""), },
357 => match &mut state.values[0..4] {
&mut [Token::LPar,Token::TySums(ref list),Token::Comma,Token::RPar] => Token::Ty(TyKind::Tuple(list.clone())),
_ => panic!(""), },
358 => match &mut state.values[0..2] {
&mut [Token::LPar,Token::RPar] => Token::Ty(TyKind::Void),
_ => panic!(""), },
359 => match &mut state.values[0] {
Token::PathGenericArgsWithoutColons(ref string) => Token::TyPrim(TyKind::Path(string.clone())),
_ => panic!(""), },
360 => match &mut state.values[0..2] {
&mut [Token::ModSep,Token::PathGenericArgsWithoutColons(_)] => Token::TyPrim(TyKind::Fixme),
_ => panic!(""), },
361 => match &mut state.values[0..3] {
&mut [Token::LittleSelf,Token::ModSep,Token::PathGenericArgsWithoutColons(_)] => Token::TyPrim(TyKind::Fixme),
_ => panic!(""), },
362 => match &mut state.values[0..4] {
&mut [Token::PathGenericArgsWithoutColons(_),Token::Bang,Token::MaybeIdent,Token::DelimitedTokenTrees(_)] => Token::TyPrim(TyKind::Fixme),
_ => panic!(""), },
363 => match &mut state.values[0..5] {
&mut [Token::ModSep,Token::PathGenericArgsWithoutColons(_),Token::Bang,Token::MaybeIdent,Token::DelimitedTokenTrees(_)] => Token::TyPrim(TyKind::Fixme),
_ => panic!(""), },
364 => match &mut state.values[0..2] {
&mut [Token::BOX,Token::Ty(_)] => Token::TyPrim(TyKind::Fixme),
_ => panic!(""), },
365 => match &mut state.values[0..3] {
&mut [Token::Star,Token::MaybeMutOrConst,Token::Ty(_)] => Token::TyPrim(TyKind::Fixme),
_ => panic!(""), },
366 => match &mut state.values[0..2] {
&mut [Token::Ampersand,Token::Ty(ref kind)] => Token::TyPrim(TyKind::Ref(Rc::new(kind.clone()))),
_ => panic!(""), },
367 => match &mut state.values[0..3] {
&mut [Token::Ampersand,Token::Mut,Token::Ty(ref kind)] => Token::TyPrim(TyKind::RefMut(Rc::new(kind.clone()))),
_ => panic!(""), },
368 => match &mut state.values[0..2] {
&mut [Token::AndAnd,Token::Ty(_)] => Token::TyPrim(TyKind::Fixme),
_ => panic!(""), },
369 => match &mut state.values[0..3] {
&mut [Token::AndAnd,Token::Mut,Token::Ty(_)] => Token::TyPrim(TyKind::Fixme),
_ => panic!(""), },
370 => match &mut state.values[0..4] {
&mut [Token::Ampersand,Token::Lifetime(ref lifetime),Token::MaybeMut(ref ismut),Token::Ty(ref t)] => Token::TyPrim(TyKind::RefLifetime(lifetime.clone(),* ismut,Rc::new(t.clone()))),
_ => panic!(""), },
371 => match &mut state.values[0..3] {
&mut [Token::LBracket,Token::Ty(_),Token::RBracket] => Token::TyPrim(TyKind::Fixme),
_ => panic!(""), },
372 => match &mut state.values[0..6] {
&mut [Token::LBracket,Token::Ty(_),Token::Comma,Token::DotDot,Token::Expr(_),Token::RBracket] => Token::TyPrim(TyKind::Fixme),
_ => panic!(""), },
373 => match &mut state.values[0..5] {
&mut [Token::LBracket,Token::Ty(_),Token::Semicolon,Token::Expr(_),Token::RBracket] => Token::TyPrim(TyKind::Fixme),
_ => panic!(""), },
374 => match &mut state.values[0..4] {
&mut [Token::Typeof,Token::LPar,Token::Expr(_),Token::RPar] => Token::TyPrim(TyKind::Fixme),
_ => panic!(""), },
375 => match &mut state.values[0] {
Token::Underscore => Token::TyPrim(TyKind::Underscore),
_ => panic!(""), },
376 => match &mut state.values[0] {
Token::TyBareFn => Token::TyPrim(TyKind::Fixme),
_ => panic!(""), },
377 => match &mut state.values[0] {
Token::ForInType => Token::TyPrim(TyKind::Fixme),
_ => panic!(""), },
378 => match &mut state.values[0..2] {
&mut [Token::FN,Token::TyFnDecl] => { (); Token::TyBareFn },
_ => panic!(""), },
379 => match &mut state.values[0..3] {
&mut [Token::Unsafe,Token::FN,Token::TyFnDecl] => { (); Token::TyBareFn },
_ => panic!(""), },
380 => match &mut state.values[0..3] {
&mut [Token::Extern,Token::FN,Token::TyFnDecl] => { (); Token::TyBareFn },
_ => panic!(""), },
381 => match &mut state.values[0..4] {
&mut [Token::Unsafe,Token::Extern,Token::FN,Token::TyFnDecl] => { (); Token::TyBareFn },
_ => panic!(""), },
382 => match &mut state.values[0..3] {
&mut [Token::GenericParams(_,_),Token::FnAnonParams,Token::RetTy(_)] => { (); Token::TyFnDecl },
_ => panic!(""), },
383 => match &mut state.values[0..6] {
&mut [Token::Unsafe,Token::Vertical,Token::AnonParams,Token::Vertical,Token::MaybeBounds,Token::RetTy(_)] => { (); Token::TyClosure },
_ => panic!(""), },
384 => match &mut state.values[0..5] {
&mut [Token::Vertical,Token::AnonParams,Token::Vertical,Token::MaybeBounds,Token::RetTy(_)] => { (); Token::TyClosure },
_ => panic!(""), },
385 => match &mut state.values[0..4] {
&mut [Token::Unsafe,Token::OrOr,Token::MaybeBounds,Token::RetTy(_)] => { (); Token::TyClosure },
_ => panic!(""), },
386 => match &mut state.values[0..3] {
&mut [Token::OrOr,Token::MaybeBounds,Token::RetTy(_)] => { (); Token::TyClosure },
_ => panic!(""), },
387 => match &mut state.values[0..5] {
&mut [Token::For,Token::LT,Token::MaybeLifetimes,Token::GT,Token::ForInTypeSuffix] => { (); Token::ForInType },
_ => panic!(""), },
388 => match &mut state.values[0] {
Token::TyBareFn => { (); Token::ForInTypeSuffix },
_ => panic!(""), },
389 => match &mut state.values[0] {
Token::TraitRef(_) => { (); Token::ForInTypeSuffix },
_ => panic!(""), },
390 => match &mut state.values[0] {
Token::TyClosure => { (); Token::ForInTypeSuffix },
_ => panic!(""), },
391 => match &mut state.values[0] {
Token::Mut => Token::MaybeMut(true),
_ => panic!(""), },
392 => Token::MaybeMut(false),
393 => match &mut state.values[0] {
Token::Mut => { (); Token::MaybeMutOrConst },
_ => panic!(""), },
394 => match &mut state.values[0] {
Token::Const => { (); Token::MaybeMutOrConst },
_ => panic!(""), },
395 => { (); Token::MaybeMutOrConst },
396 => match &mut state.values[0..2] {
&mut [Token::TyQualifiedPath,Token::MaybeBindings] => { (); Token::TyQualifiedPathAndGenericValues },
_ => panic!(""), },
397 => match &mut state.values[0..4] {
&mut [Token::TyQualifiedPath,Token::Comma,Token::TySums(_),Token::MaybeBindings] => { (); Token::TyQualifiedPathAndGenericValues },
_ => panic!(""), },
398 => match &mut state.values[0..6] {
&mut [Token::TySums(_),Token::As,Token::TraitRef(_),Token::GT,Token::ModSep,Token::Ident(_)] => { (); Token::TyQualifiedPath },
_ => panic!(""), },
399 => match &mut state.values[0..8] {
&mut [Token::TySums(_),Token::As,Token::TraitRef(_),Token::GT,Token::ModSep,Token::Ident(_),Token::Plus,Token::TyParamBounds] => { (); Token::TyQualifiedPath },
_ => panic!(""), },
400 => match &mut state.values[0] {
Token::TySums(ref qtypes) => Token::MaybeTySums(qtypes.clone()),
_ => panic!(""), },
401 => match &mut state.values[0..2] {
&mut [Token::TySums(ref qtypes),Token::Comma] => Token::MaybeTySums(qtypes.clone()),
_ => panic!(""), },
402 => Token::MaybeTySums(vec![]),
403 => match &mut state.values[0] {
Token::TySum(ref t) => Token::TySums(vec![t . clone ()]),
_ => panic!(""), },
404 => match &mut state.values[0..3] {
&mut [Token::TySums(ref qtypes),Token::Comma,Token::TySum(ref t)] => Token::TySums({let mut new=(qtypes.clone());
new.push(t.clone()); new}),
_ => panic!(""), },
405 => match &mut state.values[0] {
Token::TySumElt(ref kind) => Token::TySum(kind.clone()),
_ => panic!(""), },
406 => match &mut state.values[0..3] {
&mut [Token::TySum(ref kind),Token::Plus,Token::TySumElt(_)] => Token::TySum(kind.clone()),
_ => panic!(""), },
407 => match &mut state.values[0] {
Token::Ty(ref kind) => Token::TySumElt(TyLf::Type(kind.clone())),
_ => panic!(""), },
408 => match &mut state.values[0] {
Token::Lifetime(ref string) => Token::TySumElt(TyLf::Lifetime(string.clone())),
_ => panic!(""), },
409 => match &mut state.values[0] {
Token::TyPrimSumElt(ref t) => Token::TyPrimSum(t.clone()),
_ => panic!(""), },
410 => match &mut state.values[0..3] {
&mut [Token::TyPrimSum(ref t),Token::Plus,Token::TyPrimSumElt(_)] => Token::TyPrimSum(t.clone()),
_ => panic!(""), },
411 => match &mut state.values[0] {
Token::TyPrim(ref t) => Token::TyPrimSumElt(TyLf::Type(t.clone())),
_ => panic!(""), },
412 => match &mut state.values[0] {
Token::Lifetime(ref lifetime) => Token::TyPrimSumElt(TyLf::Lifetime(lifetime.clone())),
_ => panic!(""), },
413 => match &mut state.values[0..2] {
&mut [Token::Colon,Token::TyParamBounds] => { (); Token::MaybeTyParamBounds },
_ => panic!(""), },
414 => { (); Token::MaybeTyParamBounds },
415 => match &mut state.values[0] {
Token::Boundseq => { (); Token::TyParamBounds },
_ => panic!(""), },
416 => { (); Token::TyParamBounds },
417 => match &mut state.values[0] {
Token::Polybound => { (); Token::Boundseq },
_ => panic!(""), },
418 => match &mut state.values[0..3] {
&mut [Token::Boundseq,Token::Plus,Token::Polybound] => { (); Token::Boundseq },
_ => panic!(""), },
419 => match &mut state.values[0..5] {
&mut [Token::For,Token::LT,Token::MaybeLifetimes,Token::GT,Token::Bound] => { (); Token::Polybound },
_ => panic!(""), },
420 => match &mut state.values[0] {
Token::Bound => { (); Token::Polybound },
_ => panic!(""), },
421 => match &mut state.values[0..6] {
&mut [Token::QuestionMark,Token::For,Token::LT,Token::MaybeLifetimes,Token::GT,Token::Bound] => { (); Token::Polybound },
_ => panic!(""), },
422 => match &mut state.values[0..2] {
&mut [Token::QuestionMark,Token::Bound] => { (); Token::Polybound },
_ => panic!(""), },
423 => match &mut state.values[0] {
Token::Binding => { (); Token::Bindings },
_ => panic!(""), },
424 => match &mut state.values[0..3] {
&mut [Token::Bindings,Token::Comma,Token::Binding] => { (); Token::Bindings },
_ => panic!(""), },
425 => match &mut state.values[0..3] {
&mut [Token::Ident(_),Token::Equal,Token::Ty(_)] => { (); Token::Binding },
_ => panic!(""), },
426 => match &mut state.values[0..3] {
&mut [Token::Ident(ref s),Token::MaybeTyParamBounds,Token::MaybeTyDefault] => Token::TyParam(s.clone()),
_ => panic!(""), },
427 => match &mut state.values[0..5] {
&mut [Token::Ident(ref s),Token::QuestionMark,Token::Ident(_),Token::MaybeTyParamBounds,Token::MaybeTyDefault] => Token::TyParam(s.clone()),
_ => panic!(""), },
428 => match &mut state.values[0..2] {
&mut [Token::Colon,Token::Bounds] => { (); Token::MaybeBounds },
_ => panic!(""), },
429 => { (); Token::MaybeBounds },
430 => match &mut state.values[0] {
Token::Bounds => { (); Token::Bounds },
_ => panic!(""), },
431 => match &mut state.values[0..3] {
&mut [Token::Bounds,Token::Plus,Token::Bound] => { (); Token::Bounds },
_ => panic!(""), },
432 => match &mut state.values[0] {
Token::Lifetime(_) => { (); Token::Bound },
_ => panic!(""), },
433 => match &mut state.values[0] {
Token::TraitRef(_) => { (); Token::Bound },
_ => panic!(""), },
434 => match &mut state.values[0..2] {
&mut [Token::Colon,Token::LTBounds] => { (); Token::MaybeLTBounds },
_ => panic!(""), },
435 => { (); Token::MaybeLTBounds },
436 => match &mut state.values[0] {
Token::Lifetime(_) => { (); Token::LTBounds },
_ => panic!(""), },
437 => match &mut state.values[0..3] {
&mut [Token::LTBounds,Token::Plus,Token::Lifetime(_)] => { (); Token::LTBounds },
_ => panic!(""), },
438 => match &mut state.values[0..2] {
&mut [Token::Equal,Token::TySum(_)] => { (); Token::MaybeTyDefault },
_ => panic!(""), },
439 => { (); Token::MaybeTyDefault },
440 => match &mut state.values[0] {
Token::Lifetimes(_) => { (); Token::MaybeLifetimes },
_ => panic!(""), },
441 => match &mut state.values[0..2] {
&mut [Token::Lifetimes(_),Token::Comma] => { (); Token::MaybeLifetimes },
_ => panic!(""), },
442 => { (); Token::MaybeLifetimes },
443 => match &mut state.values[0] {
Token::LifetimeAndBounds(ref string) => Token::Lifetimes(vec![string . clone ()]),
_ => panic!(""), },
444 => match &mut state.values[0..3] {
&mut [Token::Lifetimes(ref list),Token::Comma,Token::LifetimeAndBounds(ref lifetime)] => Token::Lifetimes({let mut new=(list.clone());
new.push(lifetime.clone()); new}),
_ => panic!(""), },
445 => match &mut state.values[0..2] {
&mut [Token::LiteralLifetime(ref string),Token::MaybeLTBounds] => Token::LifetimeAndBounds(string.clone()),
_ => panic!(""), },
446 => match &mut state.values[0] {
Token::StaticLifetime => Token::LifetimeAndBounds(String::from("'static")),
_ => panic!(""), },
447 => match &mut state.values[0] {
Token::LiteralLifetime(ref string) => Token::Lifetime(string.clone()),
_ => panic!(""), },
448 => match &mut state.values[0] {
Token::StaticLifetime => Token::Lifetime(String::from("'static")),
_ => panic!(""), },
449 => match &mut state.values[0] {
Token::PathGenericArgsWithoutColons(ref path) => Token::TraitRef(path.clone()),
_ => panic!(""), },
450 => match &mut state.values[0..2] {
&mut [Token::ModSep,Token::PathGenericArgsWithoutColons(ref path)] => Token::TraitRef(path.clone()),
_ => panic!(""), },
451 => match &mut state.values[0..4] {
&mut [Token::LBrace,Token::MaybeInnerAttrs,Token::MaybeStmts(ref stmts,ref oe),Token::RBrace] => { let (x0,x1)=(stmts.clone(),oe.clone()); Token::InnerAttrsAndBlock(x0,x1) },
_ => panic!(""), },
452 => match &mut state.values[0..3] {
&mut [Token::LBrace,Token::MaybeStmts(ref list,ref option),Token::RBrace] => { let (x0,x1)=(list.clone(),option.clone()); Token::Block(x0,x1) },
_ => panic!(""), },
453 => match &mut state.values[0] {
Token::Stmts(ref list) => { let (x0,x1)=(list.clone(),None); Token::MaybeStmts(x0,x1) },
_ => panic!(""), },
454 => match &mut state.values[0..2] {
&mut [Token::Stmts(ref list),Token::NonblockExpr(ref expr)] => { let (x0,x1)=(list.clone(),Some(expr.clone())); Token::MaybeStmts(x0,x1) },
_ => panic!(""), },
455 => match &mut state.values[0] {
Token::NonblockExpr(ref expr) => { let (x0,x1)=(vec![],Some(expr.clone())); Token::MaybeStmts(x0,x1) },
_ => panic!(""), },
456 => { let (x0,x1)=(vec![],None); Token::MaybeStmts(x0,x1) },
457 => match &mut state.values[0] {
Token::Stmt(ref stmt) => Token::Stmts(vec![stmt . clone ()]),
_ => panic!(""), },
458 => match &mut state.values[0..2] {
&mut [Token::Stmts(ref stmts),Token::Stmt(ref stmt)] => Token::Stmts({let mut new=(stmts.clone());
new.push(stmt.clone()); new}),
_ => panic!(""), },
459 => match &mut state.values[0..2] {
&mut [Token::MaybeOuterAttrs(_),Token::Let(ref stmt)] => Token::Stmt(stmt.clone()),
_ => panic!(""), },
460 => match &mut state.values[0] {
Token::StmtItem(ref item) => Token::Stmt(StmtKind::Item(vec![],item.clone())),
_ => panic!(""), },
461 => match &mut state.values[0..2] {
&mut [Token::Pub,Token::StmtItem(ref item)] => Token::Stmt(StmtKind::Item(vec![],item.clone())),
_ => panic!(""), },
462 => match &mut state.values[0..2] {
&mut [Token::OuterAttrs(ref attrs),Token::StmtItem(ref item)] => Token::Stmt(StmtKind::Item(attrs.clone(),item.clone())),
_ => panic!(""), },
463 => match &mut state.values[0..3] {
&mut [Token::OuterAttrs(ref attrs),Token::Pub,Token::StmtItem(ref item)] => Token::Stmt(StmtKind::Item(attrs.clone(),item.clone())),
_ => panic!(""), },
464 => match &mut state.values[0] {
Token::FullBlockExpr(ref block) => Token::Stmt(StmtKind::Block(vec![],block.clone())),
_ => panic!(""), },
465 => match &mut state.values[0..2] {
&mut [Token::MaybeOuterAttrs(ref attrs),ref mut b @ Token::Block(_,_)] => Token::Stmt(StmtKind::Block(attrs.clone(),Rc::new(b.clone()))),
_ => panic!(""), },
466 => match &mut state.values[0..2] {
&mut [Token::NonblockExpr(ref expr),Token::Semicolon] => Token::Stmt(StmtKind::Expr(vec![],expr.clone())),
_ => panic!(""), },
467 => match &mut state.values[0..3] {
&mut [Token::OuterAttrs(ref attrs),Token::NonblockExpr(ref expr),Token::Semicolon] => Token::Stmt(StmtKind::Expr(attrs.clone(),expr.clone())),
_ => panic!(""), },
468 => match &mut state.values[0] {
Token::Semicolon => Token::Stmt(StmtKind::Empty),
_ => panic!(""), },
469 => match &mut state.values[0] {
Token::Exprs(ref list) => Token::MaybeExprs(list.clone()),
_ => panic!(""), },
470 => match &mut state.values[0..2] {
&mut [Token::Exprs(ref list),Token::Comma] => Token::MaybeExprs(list.clone()),
_ => panic!(""), },
471 => Token::MaybeExprs(vec![]),
472 => match &mut state.values[0] {
Token::Expr(ref expr) => Token::MaybeExpr(Some(expr.clone())),
_ => panic!(""), },
473 => Token::MaybeExpr(None),
474 => match &mut state.values[0] {
Token::Expr(ref expr) => Token::Exprs(vec![expr . clone ()]),
_ => panic!(""), },
475 => match &mut state.values[0..3] {
&mut [Token::Exprs(ref list),Token::Comma,Token::Expr(ref expr)] => Token::Exprs({let mut new=(list.clone());
new.push(expr.clone()); new}),
_ => panic!(""), },
476 => match &mut state.values[0] {
Token::PathGenericArgsWithColons(ref path) => Token::PathExpr(path.clone()),
_ => panic!(""), },
477 => match &mut state.values[0..2] {
&mut [Token::ModSep,Token::PathGenericArgsWithColons(ref path)] => Token::PathExpr(PathKind::Absolute(Rc::new(path.clone()))),
_ => panic!(""), },
478 => match &mut state.values[0..3] {
&mut [Token::LittleSelf,Token::ModSep,Token::PathGenericArgsWithColons(ref path)] => Token::PathExpr(PathKind::FromSelf(Rc::new(path.clone()))),
_ => panic!(""), },
479 => match &mut state.values[0] {
Token::Ident(ref s) => Token::PathGenericArgsWithColons(PathKind::Ident(s.clone())),
_ => panic!(""), },
480 => match &mut state.values[0] {
Token::Super => Token::PathGenericArgsWithColons(PathKind::Super),
_ => panic!(""), },
481 => match &mut state.values[0..3] {
&mut [Token::PathGenericArgsWithColons(ref path),Token::ModSep,Token::Ident(ref s)] => Token::PathGenericArgsWithColons(PathKind::StepIdent(Rc::new(path.clone()),s.clone())),
_ => panic!(""), },
482 => match &mut state.values[0..3] {
&mut [Token::PathGenericArgsWithColons(ref path),Token::ModSep,Token::Super] => Token::PathGenericArgsWithColons(PathKind::StepSuper(Rc::new(path.clone()))),
_ => panic!(""), },
483 => match &mut state.values[0..3] {
&mut [Token::PathGenericArgsWithColons(ref path),Token::ModSep,Token::GenericArgs(ref ga)] => Token::PathGenericArgsWithColons(PathKind::GenericArgs(Rc::new(path.clone()),ga.clone())),
_ => panic!(""), },
484 => match &mut state.values[0..4] {
&mut [Token::PathExpr(ref s),Token::Bang,Token::MaybeIdent,Token::ParensDelimitedTokenTrees(ref trees)] => { let (x0,x1,x2)=(Rc::new(Token::PathExpr(s.clone())),None,Rc::new(Token::ParensDelimitedTokenTrees(trees.clone()))); Token::MacroExpr(x0,x1,x2) },
_ => panic!(""), },
485 => match &mut state.values[0..4] {
&mut [Token::PathExpr(ref s),Token::Bang,Token::MaybeIdent,Token::BracketsDelimitedTokenTrees(ref trees)] => { let (x0,x1,x2)=(Rc::new(Token::PathExpr(s.clone())),None,Rc::new(Token::BracketsDelimitedTokenTrees(trees.clone()))); Token::MacroExpr(x0,x1,x2) },
_ => panic!(""), },
486 => match &mut state.values[0] {
ref mut e @ Token::Lit(_) => Token::NonblockExpr(ExprKind::Single(Rc::new(e.clone()))),
_ => panic!(""), },
487 => match &mut state.values[0] {
ref mut e @ Token::PathExpr(_) => Token::NonblockExpr(ExprKind::Single(Rc::new(e.clone()))),
_ => panic!(""), },
488 => match &mut state.values[0] {
ref mut e @ Token::LittleSelf => Token::NonblockExpr(ExprKind::Single(Rc::new(e.clone()))),
_ => panic!(""), },
489 => match &mut state.values[0] {
ref mut e @ Token::MacroExpr(_,_,_) => Token::NonblockExpr(ExprKind::Single(Rc::new(e.clone()))),
_ => panic!(""), },
490 => match &mut state.values[0..4] {
&mut [Token::PathExpr(ref path),Token::LBrace,Token::StructExprFields(ref fields),Token::RBrace] => Token::NonblockExpr(ExprKind::Struct(path.clone(),fields.clone())),
_ => panic!(""), },
491 => match &mut state.values[0..2] {
&mut [Token::NonblockExpr(_),Token::QuestionMark] => Token::NonblockExpr(ExprKind::Fixme),
_ => panic!(""), },
492 => match &mut state.values[0..3] {
&mut [Token::NonblockExpr(ref kind),Token::Dot,Token::PathGenericArgsWithColons(ref path)] => Token::NonblockExpr(ExprKind::Member(Rc::new(kind.clone()),path.clone())),
_ => panic!(""), },
493 => match &mut state.values[0..3] {
&mut [Token::NonblockExpr(_),Token::Dot,Token::LitInteger(_)] => Token::NonblockExpr(ExprKind::Fixme),
_ => panic!(""), },
494 => match &mut state.values[0..4] {
&mut [Token::NonblockExpr(ref kind),Token::LBracket,Token::MaybeExpr(ref option),Token::RBracket] => Token::NonblockExpr(match option { & None => ExprKind::Index(Rc::new(kind.clone()),None), & Some(ref qindex) => ExprKind::Index(Rc::new(kind.clone()),Some(Rc::new(qindex.clone()))), }),
_ => panic!(""), },
495 => match &mut state.values[0..4] {
&mut [Token::NonblockExpr(ref kind),Token::LPar,Token::MaybeExprs(ref arguments),Token::RPar] => Token::NonblockExpr(ExprKind::Call(Rc::new(kind.clone()),arguments.clone())),
_ => panic!(""), },
496 => match &mut state.values[0..3] {
&mut [Token::LBracket,Token::VecExpr,Token::RBracket] => Token::NonblockExpr(ExprKind::Fixme),
_ => panic!(""), },
497 => match &mut state.values[0..3] {
&mut [Token::LPar,Token::MaybeExprs(ref arguments),Token::RPar] => Token::NonblockExpr(ExprKind::Parentheses(arguments.clone())),
_ => panic!(""), },
498 => match &mut state.values[0] {
Token::Continue => Token::NonblockExpr(ExprKind::Fixme),
_ => panic!(""), },
499 => match &mut state.values[0..2] {
&mut [Token::Continue,Token::Lifetime(_)] => Token::NonblockExpr(ExprKind::Fixme),
_ => panic!(""), },
500 => match &mut state.values[0] {
Token::Return => Token::NonblockExpr(ExprKind::Return(None)),
_ => panic!(""), },
501 => match &mut state.values[0..2] {
&mut [Token::Return,Token::Expr(ref expr)] => Token::NonblockExpr(ExprKind::Return(Some(Rc::new(expr.clone())))),
_ => panic!(""), },
502 => match &mut state.values[0] {
Token::Break => Token::NonblockExpr(ExprKind::Break(None)),
_ => panic!(""), },
503 => match &mut state.values[0..2] {
&mut [Token::Break,Token::Lifetime(ref lifetime)] => Token::NonblockExpr(ExprKind::Break(Some(lifetime.clone()))),
_ => panic!(""), },
504 => match &mut state.values[0] {
Token::Yield => Token::NonblockExpr(ExprKind::Fixme),
_ => panic!(""), },
505 => match &mut state.values[0..2] {
&mut [Token::Yield,Token::Expr(_)] => Token::NonblockExpr(ExprKind::Fixme),
_ => panic!(""), },
506 => match &mut state.values[0..3] {
&mut [Token::NonblockExpr(_),Token::LArrow,Token::Expr(_)] => Token::NonblockExpr(ExprKind::Fixme),
_ => panic!(""), },
507 => match &mut state.values[0..3] {
&mut [Token::NonblockExpr(ref left),ref mut symbol @ Token::Equal,Token::Expr(ref right)] => Token::NonblockExpr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
508 => match &mut state.values[0..6] {
&mut [Token::NonblockExpr(ref left),ref mut symbol @ Token::LT,Token::NoSpace,Token::LT,Token::Equal,Token::Expr(ref right)] => Token::NonblockExpr(ExprKind::Fixme),
_ => panic!(""), },
509 => match &mut state.values[0..6] {
&mut [Token::NonblockExpr(ref left),ref mut symbol @ Token::GT,Token::NoSpace,Token::GT,Token::Equal,Token::Expr(ref right)] => Token::NonblockExpr(ExprKind::Fixme),
_ => panic!(""), },
510 => match &mut state.values[0..3] {
&mut [Token::NonblockExpr(ref left),ref mut symbol @ Token::MinusEqual,Token::Expr(ref right)] => Token::NonblockExpr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
511 => match &mut state.values[0..3] {
&mut [Token::NonblockExpr(ref left),ref mut symbol @ Token::AndEqual,Token::Expr(ref right)] => Token::NonblockExpr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
512 => match &mut state.values[0..3] {
&mut [Token::NonblockExpr(ref left),ref mut symbol @ Token::OrEqual,Token::Expr(ref right)] => Token::NonblockExpr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
513 => match &mut state.values[0..3] {
&mut [Token::NonblockExpr(ref left),ref mut symbol @ Token::PlusEqual,Token::Expr(ref right)] => Token::NonblockExpr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
514 => match &mut state.values[0..3] {
&mut [Token::NonblockExpr(ref left),ref mut symbol @ Token::StarEqual,Token::Expr(ref right)] => Token::NonblockExpr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
515 => match &mut state.values[0..3] {
&mut [Token::NonblockExpr(ref left),ref mut symbol @ Token::SlashEqual,Token::Expr(ref right)] => Token::NonblockExpr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
516 => match &mut state.values[0..3] {
&mut [Token::NonblockExpr(ref left),ref mut symbol @ Token::CaretEqual,Token::Expr(ref right)] => Token::NonblockExpr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
517 => match &mut state.values[0..3] {
&mut [Token::NonblockExpr(ref left),ref mut symbol @ Token::PercentEqual,Token::Expr(ref right)] => Token::NonblockExpr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
518 => match &mut state.values[0..3] {
&mut [Token::NonblockExpr(ref left),ref mut symbol @ Token::OrOr,Token::Expr(ref right)] => Token::NonblockExpr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
519 => match &mut state.values[0..3] {
&mut [Token::NonblockExpr(ref left),ref mut symbol @ Token::AndAnd,Token::Expr(ref right)] => Token::NonblockExpr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
520 => match &mut state.values[0..3] {
&mut [Token::NonblockExpr(ref left),ref mut symbol @ Token::EqualEqual,Token::Expr(ref right)] => Token::NonblockExpr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
521 => match &mut state.values[0..3] {
&mut [Token::NonblockExpr(ref left),ref mut symbol @ Token::NE,Token::Expr(ref right)] => Token::NonblockExpr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
522 => match &mut state.values[0..3] {
&mut [Token::NonblockExpr(ref left),ref mut symbol @ Token::LT,Token::Expr(ref right)] => Token::NonblockExpr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
523 => match &mut state.values[0..3] {
&mut [Token::NonblockExpr(ref left),ref mut symbol @ Token::GT,Token::Expr(ref right)] => Token::NonblockExpr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
524 => match &mut state.values[0..3] {
&mut [Token::NonblockExpr(ref left),ref mut symbol @ Token::LE,Token::Expr(ref right)] => Token::NonblockExpr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
525 => match &mut state.values[0..3] {
&mut [Token::NonblockExpr(ref left),ref mut symbol @ Token::GE,Token::Expr(ref right)] => Token::NonblockExpr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
526 => match &mut state.values[0..3] {
&mut [Token::NonblockExpr(ref left),ref mut symbol @ Token::Vertical,Token::Expr(ref right)] => Token::NonblockExpr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
527 => match &mut state.values[0..3] {
&mut [Token::NonblockExpr(ref left),ref mut symbol @ Token::Caret,Token::Expr(ref right)] => Token::NonblockExpr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
528 => match &mut state.values[0..3] {
&mut [Token::NonblockExpr(ref left),ref mut symbol @ Token::Ampersand,Token::Expr(ref right)] => Token::NonblockExpr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
529 => match &mut state.values[0..5] {
&mut [Token::NonblockExpr(ref left),Token::LT,Token::NoSpace,Token::LT,Token::Expr(ref right)] => Token::NonblockExpr(ExprKind::Fixme),
_ => panic!(""), },
530 => match &mut state.values[0..5] {
&mut [Token::NonblockExpr(ref left),ref mut symbol @ Token::GT,Token::NoSpace,Token::GT,Token::Expr(ref right)] => Token::NonblockExpr(ExprKind::Fixme),
_ => panic!(""), },
531 => match &mut state.values[0..3] {
&mut [Token::NonblockExpr(ref left),ref mut symbol @ Token::Plus,Token::Expr(ref right)] => Token::NonblockExpr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
532 => match &mut state.values[0..3] {
&mut [Token::NonblockExpr(ref left),ref mut symbol @ Token::Minus,Token::Expr(ref right)] => Token::NonblockExpr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
533 => match &mut state.values[0..3] {
&mut [Token::NonblockExpr(ref left),ref mut symbol @ Token::Star,Token::Expr(ref right)] => Token::NonblockExpr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
534 => match &mut state.values[0..3] {
&mut [Token::NonblockExpr(ref left),ref mut symbol @ Token::Slash,Token::Expr(ref right)] => Token::NonblockExpr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
535 => match &mut state.values[0..3] {
&mut [Token::NonblockExpr(ref left),ref mut symbol @ Token::Percent,Token::Expr(ref right)] => Token::NonblockExpr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
536 => match &mut state.values[0..2] {
&mut [Token::NonblockExpr(ref left),Token::DotDot] => Token::NonblockExpr(ExprKind::Range(Some(Rc::new(left.clone())),None)),
_ => panic!(""), },
537 => match &mut state.values[0..3] {
&mut [Token::NonblockExpr(ref left),Token::DotDot,Token::Expr(ref right)] => Token::NonblockExpr(ExprKind::Range(Some(Rc::new(left.clone())),Some(Rc::new(right.clone())))),
_ => panic!(""), },
538 => match &mut state.values[0..2] {
&mut [Token::DotDot,Token::Expr(ref right)] => Token::NonblockExpr(ExprKind::Range(None,Some(Rc::new(right.clone())))),
_ => panic!(""), },
539 => match &mut state.values[0] {
Token::DotDot => Token::NonblockExpr(ExprKind::Range(None,None)),
_ => panic!(""), },
540 => match &mut state.values[0..3] {
&mut [Token::NonblockExpr(_),Token::As,Token::Ty(_)] => Token::NonblockExpr(ExprKind::Fixme),
_ => panic!(""), },
541 => match &mut state.values[0..3] {
&mut [Token::NonblockExpr(_),Token::Colon,Token::Ty(_)] => Token::NonblockExpr(ExprKind::Fixme),
_ => panic!(""), },
542 => match &mut state.values[0..2] {
&mut [Token::BOX,Token::Expr(_)] => Token::NonblockExpr(ExprKind::Fixme),
_ => panic!(""), },
543 => match &mut state.values[0] {
Token::ExprQualifiedPath => Token::NonblockExpr(ExprKind::Fixme),
_ => panic!(""), },
544 => match &mut state.values[0] {
Token::NonblockPrefixExpr(ref expr) => Token::NonblockExpr(expr.clone()),
_ => panic!(""), },
545 => match &mut state.values[0] {
ref mut e @ Token::Lit(_) => Token::Expr(ExprKind::Single(Rc::new(e.clone()))),
_ => panic!(""), },
546 => match &mut state.values[0] {
ref mut e @ Token::PathExpr(_) => Token::Expr(ExprKind::Single(Rc::new(e.clone()))),
_ => panic!(""), },
547 => match &mut state.values[0] {
ref mut e @ Token::LittleSelf => Token::Expr(ExprKind::Single(Rc::new(e.clone()))),
_ => panic!(""), },
548 => match &mut state.values[0] {
ref mut e @ Token::MacroExpr(_,_,_) => Token::Expr(ExprKind::Single(Rc::new(e.clone()))),
_ => panic!(""), },
549 => match &mut state.values[0..4] {
&mut [Token::PathExpr(ref path),Token::LBrace,Token::StructExprFields(ref fields),Token::RBrace] => Token::Expr(ExprKind::Struct(path.clone(),fields.clone())),
_ => panic!(""), },
550 => match &mut state.values[0..2] {
&mut [Token::Expr(_),Token::QuestionMark] => Token::Expr(ExprKind::Fixme),
_ => panic!(""), },
551 => match &mut state.values[0..3] {
&mut [Token::Expr(ref kind),Token::Dot,Token::PathGenericArgsWithColons(ref string)] => Token::Expr(ExprKind::Member(Rc::new(kind.clone()),string.clone())),
_ => panic!(""), },
552 => match &mut state.values[0..3] {
&mut [Token::Expr(_),Token::Dot,Token::LitInteger(_)] => Token::Expr(ExprKind::Fixme),
_ => panic!(""), },
553 => match &mut state.values[0..4] {
&mut [Token::Expr(ref kind),Token::LBracket,Token::MaybeExpr(ref option),Token::RBracket] => Token::Expr(match option { & None => ExprKind::Index(Rc::new(kind.clone()),None), & Some(ref qindex) => ExprKind::Index(Rc::new(kind.clone()),Some(Rc::new(qindex.clone()))), }),
_ => panic!(""), },
554 => match &mut state.values[0..4] {
&mut [Token::Expr(ref kind),Token::LPar,Token::MaybeExprs(ref arguments),Token::RPar] => Token::Expr(ExprKind::Call(Rc::new(kind.clone()),arguments.clone())),
_ => panic!(""), },
555 => match &mut state.values[0..3] {
&mut [Token::LPar,Token::MaybeExprs(ref arguments),Token::RPar] => Token::Expr(ExprKind::Parentheses(arguments.clone())),
_ => panic!(""), },
556 => match &mut state.values[0..3] {
&mut [Token::LBracket,Token::VecExpr,Token::RBracket] => Token::Expr(ExprKind::Fixme),
_ => panic!(""), },
557 => match &mut state.values[0] {
Token::Continue => Token::Expr(ExprKind::Fixme),
_ => panic!(""), },
558 => match &mut state.values[0..2] {
&mut [Token::Continue,Token::Ident(_)] => Token::Expr(ExprKind::Fixme),
_ => panic!(""), },
559 => match &mut state.values[0] {
Token::Return => Token::Expr(ExprKind::Return(None)),
_ => panic!(""), },
560 => match &mut state.values[0..2] {
&mut [Token::Return,Token::Expr(ref expr)] => Token::Expr(ExprKind::Return(Some(Rc::new(expr.clone())))),
_ => panic!(""), },
561 => match &mut state.values[0] {
Token::Break => Token::Expr(ExprKind::Break(None)),
_ => panic!(""), },
562 => match &mut state.values[0..2] {
&mut [Token::Break,Token::Ident(ref string)] => Token::Expr(ExprKind::Break(Some(string.clone()))),
_ => panic!(""), },
563 => match &mut state.values[0] {
Token::Yield => Token::Expr(ExprKind::Fixme),
_ => panic!(""), },
564 => match &mut state.values[0..2] {
&mut [Token::Yield,Token::Expr(_)] => Token::Expr(ExprKind::Fixme),
_ => panic!(""), },
565 => match &mut state.values[0..3] {
&mut [Token::Expr(_),Token::LArrow,Token::Expr(_)] => Token::Expr(ExprKind::Fixme),
_ => panic!(""), },
566 => match &mut state.values[0..3] {
&mut [Token::Expr(ref left),ref mut symbol @ Token::Equal,Token::Expr(ref right)] => Token::Expr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
567 => match &mut state.values[0..6] {
&mut [Token::Expr(ref left),Token::LT,Token::NoSpace,Token::LT,Token::Equal,Token::Expr(ref right)] => Token::Expr(ExprKind::Fixme),
_ => panic!(""), },
568 => match &mut state.values[0..6] {
&mut [Token::Expr(ref left),ref mut symbol @ Token::GT,Token::NoSpace,Token::GT,Token::Equal,Token::Expr(ref right)] => Token::Expr(ExprKind::Fixme),
_ => panic!(""), },
569 => match &mut state.values[0..3] {
&mut [Token::Expr(ref left),ref mut symbol @ Token::MinusEqual,Token::Expr(ref right)] => Token::Expr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
570 => match &mut state.values[0..3] {
&mut [Token::Expr(ref left),ref mut symbol @ Token::AndEqual,Token::Expr(ref right)] => Token::Expr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
571 => match &mut state.values[0..3] {
&mut [Token::Expr(ref left),ref mut symbol @ Token::OrEqual,Token::Expr(ref right)] => Token::Expr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
572 => match &mut state.values[0..3] {
&mut [Token::Expr(ref left),ref mut symbol @ Token::PlusEqual,Token::Expr(ref right)] => Token::Expr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
573 => match &mut state.values[0..3] {
&mut [Token::Expr(ref left),ref mut symbol @ Token::StarEqual,Token::Expr(ref right)] => Token::Expr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
574 => match &mut state.values[0..3] {
&mut [Token::Expr(ref left),ref mut symbol @ Token::SlashEqual,Token::Expr(ref right)] => Token::Expr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
575 => match &mut state.values[0..3] {
&mut [Token::Expr(ref left),ref mut symbol @ Token::CaretEqual,Token::Expr(ref right)] => Token::Expr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
576 => match &mut state.values[0..3] {
&mut [Token::Expr(ref left),ref mut symbol @ Token::PercentEqual,Token::Expr(ref right)] => Token::Expr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
577 => match &mut state.values[0..3] {
&mut [Token::Expr(ref left),ref mut symbol @ Token::OrOr,Token::Expr(ref right)] => Token::Expr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
578 => match &mut state.values[0..3] {
&mut [Token::Expr(ref left),ref mut symbol @ Token::AndAnd,Token::Expr(ref right)] => Token::Expr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
579 => match &mut state.values[0..3] {
&mut [Token::Expr(ref left),ref mut symbol @ Token::EqualEqual,Token::Expr(ref right)] => Token::Expr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
580 => match &mut state.values[0..3] {
&mut [Token::Expr(ref left),ref mut symbol @ Token::NE,Token::Expr(ref right)] => Token::Expr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
581 => match &mut state.values[0..3] {
&mut [Token::Expr(ref left),ref mut symbol @ Token::LT,Token::Expr(ref right)] => Token::Expr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
582 => match &mut state.values[0..3] {
&mut [Token::Expr(ref left),ref mut symbol @ Token::GT,Token::Expr(ref right)] => Token::Expr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
583 => match &mut state.values[0..3] {
&mut [Token::Expr(ref left),ref mut symbol @ Token::LE,Token::Expr(ref right)] => Token::Expr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
584 => match &mut state.values[0..3] {
&mut [Token::Expr(ref left),ref mut symbol @ Token::GE,Token::Expr(ref right)] => Token::Expr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
585 => match &mut state.values[0..3] {
&mut [Token::Expr(ref left),ref mut symbol @ Token::Vertical,Token::Expr(ref right)] => Token::Expr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
586 => match &mut state.values[0..3] {
&mut [Token::Expr(ref left),ref mut symbol @ Token::Caret,Token::Expr(ref right)] => Token::Expr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
587 => match &mut state.values[0..3] {
&mut [Token::Expr(ref left),ref mut symbol @ Token::Ampersand,Token::Expr(ref right)] => Token::Expr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
588 => match &mut state.values[0..5] {
&mut [Token::Expr(ref left),ref mut symbol @ Token::LT,Token::NoSpace,Token::LT,Token::Expr(ref right)] => Token::Expr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
589 => match &mut state.values[0..5] {
&mut [Token::Expr(ref left),ref mut symbol @ Token::GT,Token::NoSpace,Token::GT,Token::Expr(ref right)] => Token::Expr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
590 => match &mut state.values[0..3] {
&mut [Token::Expr(ref left),ref mut symbol @ Token::Plus,Token::Expr(ref right)] => Token::Expr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
591 => match &mut state.values[0..3] {
&mut [Token::Expr(ref left),ref mut symbol @ Token::Minus,Token::Expr(ref right)] => Token::Expr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
592 => match &mut state.values[0..3] {
&mut [Token::Expr(ref left),ref mut symbol @ Token::Star,Token::Expr(ref right)] => Token::Expr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
593 => match &mut state.values[0..3] {
&mut [Token::Expr(ref left),ref mut symbol @ Token::Slash,Token::Expr(ref right)] => Token::Expr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
594 => match &mut state.values[0..3] {
&mut [Token::Expr(ref left),ref mut symbol @ Token::Percent,Token::Expr(ref right)] => Token::Expr(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
595 => match &mut state.values[0..2] {
&mut [Token::Expr(ref left),Token::DotDot] => Token::Expr(ExprKind::Range(Some(Rc::new(left.clone())),None)),
_ => panic!(""), },
596 => match &mut state.values[0..3] {
&mut [Token::Expr(ref left),Token::DotDot,Token::Expr(ref right)] => Token::Expr(ExprKind::Range(Some(Rc::new(left.clone())),Some(Rc::new(right.clone())))),
_ => panic!(""), },
597 => match &mut state.values[0..2] {
&mut [Token::DotDot,Token::Expr(ref right)] => Token::Expr(ExprKind::Range(None,Some(Rc::new(right.clone())))),
_ => panic!(""), },
598 => match &mut state.values[0] {
Token::DotDot => Token::Expr(ExprKind::Range(None,None)),
_ => panic!(""), },
599 => match &mut state.values[0..3] {
&mut [Token::Expr(_),Token::As,Token::Ty(_)] => Token::Expr(ExprKind::Fixme),
_ => panic!(""), },
600 => match &mut state.values[0..3] {
&mut [Token::Expr(_),Token::Colon,Token::Ty(_)] => Token::Expr(ExprKind::Fixme),
_ => panic!(""), },
601 => match &mut state.values[0..2] {
&mut [Token::BOX,Token::Expr(_)] => Token::Expr(ExprKind::Fixme),
_ => panic!(""), },
602 => match &mut state.values[0] {
Token::ExprQualifiedPath => Token::Expr(ExprKind::Fixme),
_ => panic!(""), },
603 => match &mut state.values[0] {
Token::BlockExpr(ref block) => Token::Expr(ExprKind::Single(block.clone())),
_ => panic!(""), },
604 => match &mut state.values[0] {
ref mut b @ Token::Block(_,_) => Token::Expr(ExprKind::Single(Rc::new(b.clone()))),
_ => panic!(""), },
605 => match &mut state.values[0] {
Token::NonblockPrefixExpr(ref expr) => Token::Expr(expr.clone()),
_ => panic!(""), },
606 => match &mut state.values[0] {
ref mut e @ Token::Lit(_) => Token::ExprNostruct(ExprKind::Single(Rc::new(e.clone()))),
_ => panic!(""), },
607 => match &mut state.values[0] {
ref mut e @ Token::PathExpr(_) => Token::ExprNostruct(ExprKind::Single(Rc::new(e.clone()))),
_ => panic!(""), },
608 => match &mut state.values[0] {
ref mut e @ Token::LittleSelf => Token::ExprNostruct(ExprKind::Single(Rc::new(e.clone()))),
_ => panic!(""), },
609 => match &mut state.values[0] {
ref mut e @ Token::MacroExpr(_,_,_) => Token::ExprNostruct(ExprKind::Single(Rc::new(e.clone()))),
_ => panic!(""), },
610 => match &mut state.values[0..2] {
&mut [Token::ExprNostruct(_),Token::QuestionMark] => Token::ExprNostruct(ExprKind::Fixme),
_ => panic!(""), },
611 => match &mut state.values[0..3] {
&mut [Token::ExprNostruct(ref kind),Token::Dot,Token::PathGenericArgsWithColons(ref path)] => Token::ExprNostruct(ExprKind::Member(Rc::new(kind.clone()),path.clone())),
_ => panic!(""), },
612 => match &mut state.values[0..3] {
&mut [Token::ExprNostruct(_),Token::Dot,Token::LitInteger(_)] => Token::ExprNostruct(ExprKind::Fixme),
_ => panic!(""), },
613 => match &mut state.values[0..4] {
&mut [Token::ExprNostruct(ref kind),Token::LBracket,Token::MaybeExpr(ref option),Token::RBracket] => Token::ExprNostruct(match option { & None => ExprKind::Index(Rc::new(kind.clone()),None), & Some(ref qindex) => ExprKind::Index(Rc::new(kind.clone()),Some(Rc::new(qindex.clone()))), }),
_ => panic!(""), },
614 => match &mut state.values[0..4] {
&mut [Token::ExprNostruct(ref kind),Token::LPar,Token::MaybeExprs(ref arguments),Token::RPar] => Token::ExprNostruct(ExprKind::Call(Rc::new(kind.clone()),arguments.clone())),
_ => panic!(""), },
615 => match &mut state.values[0..3] {
&mut [Token::LBracket,Token::VecExpr,Token::RBracket] => Token::ExprNostruct(ExprKind::Fixme),
_ => panic!(""), },
616 => match &mut state.values[0..3] {
&mut [Token::LPar,Token::MaybeExprs(ref arguments),Token::RPar] => Token::ExprNostruct(ExprKind::Parentheses(arguments.clone())),
_ => panic!(""), },
617 => match &mut state.values[0] {
Token::Continue => Token::ExprNostruct(ExprKind::Fixme),
_ => panic!(""), },
618 => match &mut state.values[0..2] {
&mut [Token::Continue,Token::Ident(_)] => Token::ExprNostruct(ExprKind::Fixme),
_ => panic!(""), },
619 => match &mut state.values[0] {
Token::Return => Token::ExprNostruct(ExprKind::Return(None)),
_ => panic!(""), },
620 => match &mut state.values[0..2] {
&mut [Token::Return,Token::Expr(ref expr)] => Token::ExprNostruct(ExprKind::Return(Some(Rc::new(expr.clone())))),
_ => panic!(""), },
621 => match &mut state.values[0] {
Token::Break => Token::ExprNostruct(ExprKind::Break(None)),
_ => panic!(""), },
622 => match &mut state.values[0..2] {
&mut [Token::Break,Token::Ident(ref string)] => Token::ExprNostruct(ExprKind::Break(Some(string.clone()))),
_ => panic!(""), },
623 => match &mut state.values[0] {
Token::Yield => Token::ExprNostruct(ExprKind::Fixme),
_ => panic!(""), },
624 => match &mut state.values[0..2] {
&mut [Token::Yield,Token::Expr(_)] => Token::ExprNostruct(ExprKind::Fixme),
_ => panic!(""), },
625 => match &mut state.values[0..3] {
&mut [Token::ExprNostruct(ref left),ref mut symbol @ Token::LArrow,Token::ExprNostruct(ref right)] => Token::ExprNostruct(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
626 => match &mut state.values[0..3] {
&mut [Token::ExprNostruct(ref left),ref mut symbol @ Token::Equal,Token::ExprNostruct(ref right)] => Token::ExprNostruct(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
627 => match &mut state.values[0..6] {
&mut [Token::ExprNostruct(ref left),ref mut symbol @ Token::LT,Token::NoSpace,Token::LT,Token::Equal,Token::ExprNostruct(ref right)] => Token::ExprNostruct(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
628 => match &mut state.values[0..6] {
&mut [Token::ExprNostruct(ref left),ref mut symbol @ Token::GT,Token::NoSpace,Token::GT,Token::Equal,Token::ExprNostruct(ref right)] => Token::ExprNostruct(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
629 => match &mut state.values[0..3] {
&mut [Token::ExprNostruct(ref left),ref mut symbol @ Token::MinusEqual,Token::ExprNostruct(ref right)] => Token::ExprNostruct(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
630 => match &mut state.values[0..3] {
&mut [Token::ExprNostruct(ref left),ref mut symbol @ Token::AndEqual,Token::ExprNostruct(ref right)] => Token::ExprNostruct(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
631 => match &mut state.values[0..3] {
&mut [Token::ExprNostruct(ref left),ref mut symbol @ Token::OrEqual,Token::ExprNostruct(ref right)] => Token::ExprNostruct(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
632 => match &mut state.values[0..3] {
&mut [Token::ExprNostruct(ref left),ref mut symbol @ Token::PlusEqual,Token::ExprNostruct(ref right)] => Token::ExprNostruct(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
633 => match &mut state.values[0..3] {
&mut [Token::ExprNostruct(ref left),ref mut symbol @ Token::StarEqual,Token::ExprNostruct(ref right)] => Token::ExprNostruct(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
634 => match &mut state.values[0..3] {
&mut [Token::ExprNostruct(ref left),ref mut symbol @ Token::SlashEqual,Token::ExprNostruct(ref right)] => Token::ExprNostruct(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
635 => match &mut state.values[0..3] {
&mut [Token::ExprNostruct(ref left),ref mut symbol @ Token::CaretEqual,Token::ExprNostruct(ref right)] => Token::ExprNostruct(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
636 => match &mut state.values[0..3] {
&mut [Token::ExprNostruct(ref left),ref mut symbol @ Token::PercentEqual,Token::ExprNostruct(ref right)] => Token::ExprNostruct(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
637 => match &mut state.values[0..3] {
&mut [Token::ExprNostruct(ref left),ref mut symbol @ Token::OrOr,Token::ExprNostruct(ref right)] => Token::ExprNostruct(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
638 => match &mut state.values[0..3] {
&mut [Token::ExprNostruct(ref left),ref mut symbol @ Token::AndAnd,Token::ExprNostruct(ref right)] => Token::ExprNostruct(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
639 => match &mut state.values[0..3] {
&mut [Token::ExprNostruct(ref left),ref mut symbol @ Token::EqualEqual,Token::ExprNostruct(ref right)] => Token::ExprNostruct(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
640 => match &mut state.values[0..3] {
&mut [Token::ExprNostruct(ref left),ref mut symbol @ Token::NE,Token::ExprNostruct(ref right)] => Token::ExprNostruct(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
641 => match &mut state.values[0..3] {
&mut [Token::ExprNostruct(ref left),ref mut symbol @ Token::LT,Token::ExprNostruct(ref right)] => Token::ExprNostruct(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
642 => match &mut state.values[0..3] {
&mut [Token::ExprNostruct(ref left),ref mut symbol @ Token::GT,Token::ExprNostruct(ref right)] => Token::ExprNostruct(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
643 => match &mut state.values[0..3] {
&mut [Token::ExprNostruct(ref left),ref mut symbol @ Token::LE,Token::ExprNostruct(ref right)] => Token::ExprNostruct(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
644 => match &mut state.values[0..3] {
&mut [Token::ExprNostruct(ref left),ref mut symbol @ Token::GE,Token::ExprNostruct(ref right)] => Token::ExprNostruct(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
645 => match &mut state.values[0..3] {
&mut [Token::ExprNostruct(ref left),ref mut symbol @ Token::Vertical,Token::ExprNostruct(ref right)] => Token::ExprNostruct(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
646 => match &mut state.values[0..3] {
&mut [Token::ExprNostruct(ref left),ref mut symbol @ Token::Caret,Token::ExprNostruct(ref right)] => Token::ExprNostruct(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
647 => match &mut state.values[0..3] {
&mut [Token::ExprNostruct(ref left),ref mut symbol @ Token::Ampersand,Token::ExprNostruct(ref right)] => Token::ExprNostruct(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
648 => match &mut state.values[0..5] {
&mut [Token::ExprNostruct(ref left),ref mut symbol @ Token::LT,Token::NoSpace,Token::LT,Token::ExprNostruct(ref right)] => Token::ExprNostruct(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
649 => match &mut state.values[0..5] {
&mut [Token::ExprNostruct(ref left),ref mut symbol @ Token::GT,Token::NoSpace,Token::GT,Token::ExprNostruct(ref right)] => Token::ExprNostruct(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
650 => match &mut state.values[0..3] {
&mut [Token::ExprNostruct(ref left),ref mut symbol @ Token::Plus,Token::ExprNostruct(ref right)] => Token::ExprNostruct(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
651 => match &mut state.values[0..3] {
&mut [Token::ExprNostruct(ref left),ref mut symbol @ Token::Minus,Token::ExprNostruct(ref right)] => Token::ExprNostruct(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
652 => match &mut state.values[0..3] {
&mut [Token::ExprNostruct(ref left),ref mut symbol @ Token::Star,Token::ExprNostruct(ref right)] => Token::ExprNostruct(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
653 => match &mut state.values[0..3] {
&mut [Token::ExprNostruct(ref left),ref mut symbol @ Token::Slash,Token::ExprNostruct(ref right)] => Token::ExprNostruct(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
654 => match &mut state.values[0..3] {
&mut [Token::ExprNostruct(ref left),ref mut symbol @ Token::Percent,Token::ExprNostruct(ref right)] => Token::ExprNostruct(ExprKind::Infix(Rc::new(left.clone()),Rc::new(symbol.clone()),Rc::new(right.clone()))),
_ => panic!(""), },
655 => match &mut state.values[0..2] {
&mut [Token::ExprNostruct(ref left),Token::DotDot] => Token::ExprNostruct(ExprKind::Range(Some(Rc::new(left.clone())),None)),
_ => panic!(""), },
656 => match &mut state.values[0..3] {
&mut [Token::ExprNostruct(ref left),Token::DotDot,Token::ExprNostruct(ref right)] => Token::ExprNostruct(ExprKind::Range(Some(Rc::new(left.clone())),Some(Rc::new(right.clone())))),
_ => panic!(""), },
657 => match &mut state.values[0..2] {
&mut [Token::DotDot,Token::ExprNostruct(ref right)] => Token::ExprNostruct(ExprKind::Range(None,Some(Rc::new(right.clone())))),
_ => panic!(""), },
658 => match &mut state.values[0] {
Token::DotDot => Token::ExprNostruct(ExprKind::Range(None,None)),
_ => panic!(""), },
659 => match &mut state.values[0..3] {
&mut [Token::ExprNostruct(_),Token::As,Token::Ty(_)] => Token::ExprNostruct(ExprKind::Fixme),
_ => panic!(""), },
660 => match &mut state.values[0..3] {
&mut [Token::ExprNostruct(_),Token::Colon,Token::Ty(_)] => Token::ExprNostruct(ExprKind::Fixme),
_ => panic!(""), },
661 => match &mut state.values[0..2] {
&mut [Token::BOX,Token::ExprNostruct(_)] => Token::ExprNostruct(ExprKind::Fixme),
_ => panic!(""), },
662 => match &mut state.values[0] {
Token::ExprQualifiedPath => Token::ExprNostruct(ExprKind::Fixme),
_ => panic!(""), },
663 => match &mut state.values[0] {
Token::BlockExpr(_) => Token::ExprNostruct(ExprKind::Fixme),
_ => panic!(""), },
664 => match &mut state.values[0] {
Token::Block(_,_) => Token::ExprNostruct(ExprKind::Fixme),
_ => panic!(""), },
665 => match &mut state.values[0] {
Token::NonblockPrefixExprNostruct(ref expr) => Token::ExprNostruct(expr.clone()),
_ => panic!(""), },
666 => match &mut state.values[0..2] {
&mut [ref mut symbol @ Token::Minus,Token::ExprNostruct(ref expr)] => Token::NonblockPrefixExprNostruct(ExprKind::Prefix(Rc::new(symbol.clone()),Rc::new(expr.clone()))),
_ => panic!(""), },
667 => match &mut state.values[0..2] {
&mut [ref mut symbol @ Token::Bang,Token::ExprNostruct(ref expr)] => Token::NonblockPrefixExprNostruct(ExprKind::Prefix(Rc::new(symbol.clone()),Rc::new(expr.clone()))),
_ => panic!(""), },
668 => match &mut state.values[0..2] {
&mut [ref mut symbol @ Token::Star,Token::ExprNostruct(ref expr)] => Token::NonblockPrefixExprNostruct(ExprKind::Prefix(Rc::new(symbol.clone()),Rc::new(expr.clone()))),
_ => panic!(""), },
669 => match &mut state.values[0..3] {
&mut [Token::Ampersand,Token::MaybeMut(ref ismut),Token::ExprNostruct(ref expr)] => Token::NonblockPrefixExprNostruct(if * ismut { ExprKind::RefMut(Rc::new(expr.clone()))} else { ExprKind::Ref(Rc::new(expr.clone()))}),
_ => panic!(""), },
670 => match &mut state.values[0..3] {
&mut [Token::AndAnd,Token::MaybeMut(_),Token::ExprNostruct(_)] => Token::NonblockPrefixExprNostruct(ExprKind::Fixme),
_ => panic!(""), },
671 => match &mut state.values[0] {
Token::LambdaExprNostruct(ref expr) => Token::NonblockPrefixExprNostruct(expr.clone()),
_ => panic!(""), },
672 => match &mut state.values[0..2] {
&mut [Token::Move,Token::LambdaExprNostruct(ref expr)] => Token::NonblockPrefixExprNostruct(expr.clone()),
_ => panic!(""), },
673 => match &mut state.values[0..2] {
&mut [ref mut symbol @ Token::Minus,Token::Expr(ref expr)] => Token::NonblockPrefixExpr(ExprKind::Prefix(Rc::new(symbol.clone()),Rc::new(expr.clone()))),
_ => panic!(""), },
674 => match &mut state.values[0..2] {
&mut [ref mut symbol @ Token::Bang,Token::Expr(ref expr)] => Token::NonblockPrefixExpr(ExprKind::Prefix(Rc::new(symbol.clone()),Rc::new(expr.clone()))),
_ => panic!(""), },
675 => match &mut state.values[0..2] {
&mut [ref mut symbol @ Token::Star,Token::Expr(ref expr)] => Token::NonblockPrefixExpr(ExprKind::Prefix(Rc::new(symbol.clone()),Rc::new(expr.clone()))),
_ => panic!(""), },
676 => match &mut state.values[0..3] {
&mut [Token::Ampersand,Token::MaybeMut(ref ismut),Token::Expr(ref expr)] => Token::NonblockPrefixExpr(if * ismut { ExprKind::RefMut(Rc::new(expr.clone()))} else { ExprKind::Ref(Rc::new(expr.clone()))}),
_ => panic!(""), },
677 => match &mut state.values[0..3] {
&mut [Token::AndAnd,Token::MaybeMut(_),Token::Expr(ref expr)] => Token::NonblockPrefixExpr(ExprKind::Fixme),
_ => panic!(""), },
678 => match &mut state.values[0] {
Token::LambdaExpr(ref expr) => Token::NonblockPrefixExpr(expr.clone()),
_ => panic!(""), },
679 => match &mut state.values[0..2] {
&mut [Token::Move,Token::LambdaExpr(ref expr)] => Token::NonblockPrefixExpr(expr.clone()),
_ => panic!(""), },
680 => match &mut state.values[0..7] {
&mut [Token::LT,Token::TySum(_),Token::MaybeAsTraitRef,Token::GT,Token::ModSep,Token::Ident(_),Token::MaybeQPathParams] => { (); Token::ExprQualifiedPath },
_ => panic!(""), },
681 => match &mut state.values[0..2] {
&mut [Token::ModSep,Token::GenericArgs(_)] => { (); Token::MaybeQPathParams },
_ => panic!(""), },
682 => { (); Token::MaybeQPathParams },
683 => match &mut state.values[0..2] {
&mut [Token::As,Token::TraitRef(_)] => { (); Token::MaybeAsTraitRef },
_ => panic!(""), },
684 => { (); Token::MaybeAsTraitRef },
685 => match &mut state.values[0..3] {
&mut [Token::OrOr,Token::RetTy(ref ot),Token::Expr(ref expr)] => Token::LambdaExpr(ExprKind::Lambda(vec![],ot.clone(),Rc::new(expr.clone()))),
_ => panic!(""), },
686 => match &mut state.values[0..4] {
&mut [Token::Vertical,Token::Vertical,Token::RetTy(ref ot),Token::Expr(ref expr)] => Token::LambdaExpr(ExprKind::Lambda(vec![],ot.clone(),Rc::new(expr.clone()))),
_ => panic!(""), },
687 => match &mut state.values[0..5] {
&mut [Token::Vertical,Token::InferrableParams(ref params),Token::Vertical,Token::RetTy(ref ot),Token::Expr(ref expr)] => Token::LambdaExpr(ExprKind::Lambda(params.clone(),ot.clone(),Rc::new(expr.clone()))),
_ => panic!(""), },
688 => match &mut state.values[0..4] {
&mut [Token::Vertical,Token::InferrableParams(ref params),Token::OrOr,Token::LambdaExprNoFirstBar(ref expr)] => Token::LambdaExpr(ExprKind::Lambda(params.clone(),None,Rc::new(expr.clone()))),
_ => panic!(""), },
689 => match &mut state.values[0..3] {
&mut [Token::Vertical,Token::RetTy(ref ot),Token::Expr(ref expr)] => Token::LambdaExprNoFirstBar(ExprKind::Lambda(vec![],ot.clone(),Rc::new(expr.clone()))),
_ => panic!(""), },
690 => match &mut state.values[0..4] {
&mut [Token::InferrableParams(ref params),Token::Vertical,Token::RetTy(ref ot),Token::Expr(ref expr)] => Token::LambdaExprNoFirstBar(ExprKind::Lambda(params.clone(),ot.clone(),Rc::new(expr.clone()))),
_ => panic!(""), },
691 => match &mut state.values[0..3] {
&mut [Token::InferrableParams(ref params),Token::OrOr,Token::LambdaExprNoFirstBar(ref expr)] => Token::LambdaExprNoFirstBar(ExprKind::Lambda(params.clone(),None,Rc::new(expr.clone()))),
_ => panic!(""), },
692 => match &mut state.values[0..2] {
&mut [Token::OrOr,Token::ExprNostruct(ref expr)] => Token::LambdaExprNostruct(ExprKind::Lambda(vec![],None,Rc::new(expr.clone()))),
_ => panic!(""), },
693 => match &mut state.values[0..4] {
&mut [Token::Vertical,Token::Vertical,Token::RetTy(ref ot),Token::ExprNostruct(ref expr)] => Token::LambdaExprNostruct(ExprKind::Lambda(vec![],ot.clone(),Rc::new(expr.clone()))),
_ => panic!(""), },
694 => match &mut state.values[0..4] {
&mut [Token::Vertical,Token::InferrableParams(ref params),Token::Vertical,Token::ExprNostruct(ref expr)] => Token::LambdaExprNostruct(ExprKind::Lambda(params.clone(),None,Rc::new(expr.clone()))),
_ => panic!(""), },
695 => match &mut state.values[0..4] {
&mut [Token::Vertical,Token::InferrableParams(ref params),Token::OrOr,Token::LambdaExprNostructNoFirstBar(ref expr)] => Token::LambdaExprNostruct(ExprKind::Lambda(params.clone(),None,Rc::new(expr.clone()))),
_ => panic!(""), },
696 => match &mut state.values[0..3] {
&mut [Token::Vertical,Token::RetTy(ref ot),Token::ExprNostruct(ref expr)] => Token::LambdaExprNostructNoFirstBar(ExprKind::Lambda(vec![],ot.clone(),Rc::new(expr.clone()))),
_ => panic!(""), },
697 => match &mut state.values[0..4] {
&mut [Token::InferrableParams(ref params),Token::Vertical,Token::RetTy(ref ot),Token::ExprNostruct(ref expr)] => Token::LambdaExprNostructNoFirstBar(ExprKind::Lambda(params.clone(),ot.clone(),Rc::new(expr.clone()))),
_ => panic!(""), },
698 => match &mut state.values[0..3] {
&mut [Token::InferrableParams(ref params),Token::OrOr,Token::LambdaExprNostructNoFirstBar(ref expr)] => Token::LambdaExprNostructNoFirstBar(ExprKind::Lambda(params.clone(),None,Rc::new(expr.clone()))),
_ => panic!(""), },
699 => match &mut state.values[0] {
Token::MaybeExprs(_) => { (); Token::VecExpr },
_ => panic!(""), },
700 => match &mut state.values[0..3] {
&mut [Token::Exprs(_),Token::Semicolon,Token::Expr(_)] => { (); Token::VecExpr },
_ => panic!(""), },
701 => match &mut state.values[0] {
Token::FieldInits(ref list) => Token::StructExprFields(list.clone()),
_ => panic!(""), },
702 => match &mut state.values[0..2] {
&mut [Token::FieldInits(ref list),Token::Comma] => Token::StructExprFields(list.clone()),
_ => panic!(""), },
703 => match &mut state.values[0..2] {
&mut [Token::MaybeFieldInits(ref list),Token::DefaultFieldInit] => Token::StructExprFields(list.clone()),
_ => panic!(""), },
704 => Token::StructExprFields(vec![]),
705 => match &mut state.values[0] {
Token::FieldInits(ref list) => Token::MaybeFieldInits(list.clone()),
_ => panic!(""), },
706 => match &mut state.values[0..2] {
&mut [Token::FieldInits(ref list),Token::Comma] => Token::MaybeFieldInits(list.clone()),
_ => panic!(""), },
707 => Token::MaybeFieldInits(vec![]),
708 => match &mut state.values[0] {
Token::FieldInit(ref id,ref oe) => Token::FieldInits(vec![(id . clone () , oe . clone ())]),
_ => panic!(""), },
709 => match &mut state.values[0..3] {
&mut [Token::FieldInits(ref list),Token::Comma,Token::FieldInit(ref id,ref oe)] => Token::FieldInits({let mut new=(list.clone());
new.push((id.clone(),oe.clone())); new}),
_ => panic!(""), },
710 => match &mut state.values[0] {
Token::Ident(ref id) => { let (x0,x1)=(id.clone(),None); Token::FieldInit(x0,x1) },
_ => panic!(""), },
711 => match &mut state.values[0..3] {
&mut [Token::Ident(ref id),Token::Colon,Token::Expr(ref expr)] => { let (x0,x1)=(id.clone(),Some(expr.clone())); Token::FieldInit(x0,x1) },
_ => panic!(""), },
712 => match &mut state.values[0..3] {
&mut [Token::LitInteger(ref number),Token::Colon,Token::Expr(ref expr)] => { let (x0,x1)=(number.to_string(),Some(expr.clone())); Token::FieldInit(x0,x1) },
_ => panic!(""), },
713 => match &mut state.values[0..2] {
&mut [Token::DotDot,Token::Expr(_)] => { (); Token::DefaultFieldInit },
_ => panic!(""), },
714 => match &mut state.values[0] {
ref mut e @ Token::ExprMatch(_,_) => Token::BlockExpr(Rc::new(e.clone())),
_ => panic!(""), },
715 => match &mut state.values[0] {
ref mut e @ Token::ExprIf(_,_,_) => Token::BlockExpr(Rc::new(e.clone())),
_ => panic!(""), },
716 => match &mut state.values[0] {
ref mut e @ Token::ExprIfLet(_,_,_,_) => Token::BlockExpr(Rc::new(e.clone())),
_ => panic!(""), },
717 => match &mut state.values[0] {
ref mut e @ Token::ExprWhile(_,_) => Token::BlockExpr(Rc::new(e.clone())),
_ => panic!(""), },
718 => match &mut state.values[0] {
ref mut e @ Token::ExprWhileLet => Token::BlockExpr(Rc::new(e.clone())),
_ => panic!(""), },
719 => match &mut state.values[0] {
ref mut e @ Token::ExprLoop(_) => Token::BlockExpr(Rc::new(e.clone())),
_ => panic!(""), },
720 => match &mut state.values[0] {
ref mut e @ Token::ExprFor(_,_,_) => Token::BlockExpr(Rc::new(e.clone())),
_ => panic!(""), },
721 => match &mut state.values[0..2] {
&mut [Token::Unsafe,ref mut e @ Token::Block(_,_)] => Token::BlockExpr(Rc::new(e.clone())),
_ => panic!(""), },
722 => match &mut state.values[0..4] {
&mut [Token::PathExpr(_),ref mut symbol @ Token::Bang,Token::MaybeIdent,Token::BracesDelimitedTokenTrees(_)] => Token::BlockExpr(Rc::new(symbol.clone())),
_ => panic!(""), },
723 => match &mut state.values[0] {
Token::BlockExpr(ref block) => Token::FullBlockExpr(block.clone()),
_ => panic!(""), },
724 => match &mut state.values[0] {
ref mut e @ Token::BlockExprDot => Token::FullBlockExpr(Rc::new(e.clone())),
_ => panic!(""), },
725 => match &mut state.values[0..3] {
&mut [Token::BlockExpr(_),Token::Dot,Token::PathGenericArgsWithColons(_)] => { (); Token::BlockExprDot },
_ => panic!(""), },
726 => match &mut state.values[0..3] {
&mut [Token::BlockExprDot,Token::Dot,Token::PathGenericArgsWithColons(_)] => { (); Token::BlockExprDot },
_ => panic!(""), },
727 => match &mut state.values[0..6] {
&mut [Token::BlockExpr(_),Token::Dot,Token::PathGenericArgsWithColons(_),Token::LBracket,Token::MaybeExpr(_),Token::RBracket] => { (); Token::BlockExprDot },
_ => panic!(""), },
728 => match &mut state.values[0..6] {
&mut [Token::BlockExprDot,Token::Dot,Token::PathGenericArgsWithColons(_),Token::LBracket,Token::MaybeExpr(_),Token::RBracket] => { (); Token::BlockExprDot },
_ => panic!(""), },
729 => match &mut state.values[0..6] {
&mut [Token::BlockExpr(_),Token::Dot,Token::PathGenericArgsWithColons(_),Token::LPar,Token::MaybeExprs(_),Token::RPar] => { (); Token::BlockExprDot },
_ => panic!(""), },
730 => match &mut state.values[0..6] {
&mut [Token::BlockExprDot,Token::Dot,Token::PathGenericArgsWithColons(_),Token::LPar,Token::MaybeExprs(_),Token::RPar] => { (); Token::BlockExprDot },
_ => panic!(""), },
731 => match &mut state.values[0..3] {
&mut [Token::BlockExpr(_),Token::Dot,Token::LitInteger(_)] => { (); Token::BlockExprDot },
_ => panic!(""), },
732 => match &mut state.values[0..3] {
&mut [Token::BlockExprDot,Token::Dot,Token::LitInteger(_)] => { (); Token::BlockExprDot },
_ => panic!(""), },
733 => match &mut state.values[0..4] {
&mut [Token::Match,Token::ExprNostruct(ref expr),Token::LBrace,Token::RBrace] => { let (x0,x1)=(expr.clone(),vec![]); Token::ExprMatch(x0,x1) },
_ => panic!(""), },
734 => match &mut state.values[0..5] {
&mut [Token::Match,Token::ExprNostruct(ref expr),Token::LBrace,Token::MatchClauses(ref list),Token::RBrace] => { let (x0,x1)=(expr.clone(),list.clone()); Token::ExprMatch(x0,x1) },
_ => panic!(""), },
735 => match &mut state.values[0..6] {
&mut [Token::Match,Token::ExprNostruct(ref expr),Token::LBrace,Token::MatchClauses(ref list),ref mut clause @ Token::NonblockMatchClause(_,_,_),Token::RBrace] => { let (x0,x1)={let mut new=(list.clone());
new.push(Rc::new(clause.clone())); (expr.clone(),new)}; Token::ExprMatch(x0,x1) },
_ => panic!(""), },
736 => match &mut state.values[0..5] {
&mut [Token::Match,Token::ExprNostruct(ref expr),Token::LBrace,ref mut clause @ Token::NonblockMatchClause(_,_,_),Token::RBrace] => { let (x0,x1)=(expr.clone(),vec![Rc :: new (clause . clone ())]); Token::ExprMatch(x0,x1) },
_ => panic!(""), },
737 => match &mut state.values[0] {
ref mut clause @ Token::MatchClause(_,_,_) => Token::MatchClauses(vec![Rc :: new (clause . clone ())]),
_ => panic!(""), },
738 => match &mut state.values[0..2] {
&mut [Token::MatchClauses(ref clauses),ref mut clause @ Token::MatchClause(_,_,_)] => Token::MatchClauses({let mut new=(clauses.clone());
new.push(Rc::new(clause.clone())); new}),
_ => panic!(""), },
739 => match &mut state.values[0..2] {
&mut [Token::NonblockMatchClause(ref attributes,ref pattern,ref expression),Token::Comma] => { let (x0,x1,x2)=(attributes.clone(),pattern.clone(),expression.clone()); Token::MatchClause(x0,x1,x2) },
_ => panic!(""), },
740 => match &mut state.values[0] {
Token::BlockMatchClause(ref attributes,ref pattern,ref expression) => { let (x0,x1,x2)=(attributes.clone(),pattern.clone(),expression.clone()); Token::MatchClause(x0,x1,x2) },
_ => panic!(""), },
741 => match &mut state.values[0..2] {
&mut [Token::BlockMatchClause(ref attributes,ref pattern,ref expression),Token::Comma] => { let (x0,x1,x2)=(attributes.clone(),pattern.clone(),expression.clone()); Token::MatchClause(x0,x1,x2) },
_ => panic!(""), },
742 => match &mut state.values[0..5] {
&mut [Token::MaybeOuterAttrs(ref attributes),Token::PatsOr(ref pattern),Token::MaybeGuard,Token::FatArrow,ref mut e @ Token::NonblockExpr(_)] => { let (x0,x1,x2)=(attributes.clone(),pattern.clone(),Rc::new(e.clone())); Token::NonblockMatchClause(x0,x1,x2) },
_ => panic!(""), },
743 => match &mut state.values[0..5] {
&mut [Token::MaybeOuterAttrs(ref attributes),Token::PatsOr(ref pattern),Token::MaybeGuard,Token::FatArrow,ref mut e @ Token::BlockExprDot] => { let (x0,x1,x2)=(attributes.clone(),pattern.clone(),Rc::new(e.clone())); Token::NonblockMatchClause(x0,x1,x2) },
_ => panic!(""), },
744 => match &mut state.values[0..5] {
&mut [Token::MaybeOuterAttrs(ref attributes),Token::PatsOr(ref pattern),Token::MaybeGuard,Token::FatArrow,ref mut e @ Token::Block(_,_)] => { let (x0,x1,x2)=(attributes.clone(),pattern.clone(),Rc::new(e.clone())); Token::BlockMatchClause(x0,x1,x2) },
_ => panic!(""), },
745 => match &mut state.values[0..5] {
&mut [Token::MaybeOuterAttrs(ref attributes),Token::PatsOr(ref pattern),Token::MaybeGuard,Token::FatArrow,ref mut e @ Token::BlockExpr(_)] => { let (x0,x1,x2)=(attributes.clone(),pattern.clone(),Rc::new(e.clone())); Token::BlockMatchClause(x0,x1,x2) },
_ => panic!(""), },
746 => match &mut state.values[0..2] {
&mut [Token::If,Token::ExprNostruct(_)] => { (); Token::MaybeGuard },
_ => panic!(""), },
747 => { (); Token::MaybeGuard },
748 => match &mut state.values[0..3] {
&mut [Token::If,Token::ExprNostruct(ref expr),ref mut block @ Token::Block(_,_)] => { let (x0,x1,x2)=(expr.clone(),Rc::new(block.clone()),None); Token::ExprIf(x0,x1,x2) },
_ => panic!(""), },
749 => match &mut state.values[0..5] {
&mut [Token::If,Token::ExprNostruct(ref expr),ref mut block @ Token::Block(_,_),Token::Else,Token::BlockOrIf(ref token)] => { let (x0,x1,x2)=(expr.clone(),Rc::new(block.clone()),Some(token.clone())); Token::ExprIf(x0,x1,x2) },
_ => panic!(""), },
750 => match &mut state.values[0..6] {
&mut [Token::If,Token::LiteralLet,Token::Pat(ref pattern),Token::Equal,Token::ExprNostruct(ref expr),ref mut block @ Token::Block(_,_)] => { let (x0,x1,x2,x3)=(pattern.clone(),expr.clone(),Rc::new(block.clone()),None); Token::ExprIfLet(x0,x1,x2,x3) },
_ => panic!(""), },
751 => match &mut state.values[0..8] {
&mut [Token::If,Token::LiteralLet,Token::Pat(ref pattern),Token::Equal,Token::ExprNostruct(ref expr),ref mut block @ Token::Block(_,_),Token::Else,Token::BlockOrIf(ref token)] => { let (x0,x1,x2,x3)=(pattern.clone(),expr.clone(),Rc::new(block.clone()),Some(token.clone())); Token::ExprIfLet(x0,x1,x2,x3) },
_ => panic!(""), },
752 => match &mut state.values[0] {
ref mut e @ Token::Block(_,_) => Token::BlockOrIf(Rc::new(e.clone())),
_ => panic!(""), },
753 => match &mut state.values[0] {
ref mut e @ Token::ExprIf(_,_,_) => Token::BlockOrIf(Rc::new(e.clone())),
_ => panic!(""), },
754 => match &mut state.values[0] {
ref mut e @ Token::ExprIfLet(_,_,_,_) => Token::BlockOrIf(Rc::new(e.clone())),
_ => panic!(""), },
755 => match &mut state.values[0..4] {
&mut [Token::MaybeLabel,Token::While,Token::ExprNostruct(ref expr),ref mut block @ Token::Block(_,_)] => { let (x0,x1)=(expr.clone(),Rc::new(block.clone())); Token::ExprWhile(x0,x1) },
_ => panic!(""), },
756 => match &mut state.values[0..7] {
&mut [Token::MaybeLabel,Token::While,Token::LiteralLet,Token::Pat(_),Token::Equal,Token::ExprNostruct(_),Token::Block(_,_)] => { (); Token::ExprWhileLet },
_ => panic!(""), },
757 => match &mut state.values[0..3] {
&mut [Token::MaybeLabel,Token::Loop,ref mut block @ Token::Block(_,_)] => Token::ExprLoop((Rc::new(block.clone()))),
_ => panic!(""), },
758 => match &mut state.values[0..6] {
&mut [Token::MaybeLabel,Token::For,Token::Pat(ref pattern),Token::In,Token::ExprNostruct(ref expr),ref mut block @ Token::Block(_,_)] => { let (x0,x1,x2)=(pattern.clone(),expr.clone(),Rc::new(block.clone())); Token::ExprFor(x0,x1,x2) },
_ => panic!(""), },
759 => match &mut state.values[0..2] {
&mut [Token::Lifetime(_),Token::Colon] => { (); Token::MaybeLabel },
_ => panic!(""), },
760 => { (); Token::MaybeLabel },
761 => match &mut state.values[0..5] {
&mut [Token::LiteralLet,Token::Pat(ref pattern),Token::MaybeTyAscription(ref option_type),Token::MaybeInitExpr(ref option_expr),Token::Semicolon] => Token::Let(StmtKind::Let(pattern.clone(),option_type.clone(),option_expr.clone())),
_ => panic!(""), },
762 => match &mut state.values[0] {
ref mut literal @ Token::LitByte => Token::Lit(Rc::new(literal.clone())),
_ => panic!(""), },
763 => match &mut state.values[0] {
ref mut literal @ Token::LitChar(_) => Token::Lit(Rc::new(literal.clone())),
_ => panic!(""), },
764 => match &mut state.values[0] {
ref mut literal @ Token::LitInteger(_) => Token::Lit(Rc::new(literal.clone())),
_ => panic!(""), },
765 => match &mut state.values[0] {
ref mut literal @ Token::LitFloat => Token::Lit(Rc::new(literal.clone())),
_ => panic!(""), },
766 => match &mut state.values[0] {
ref mut literal @ Token::True => Token::Lit(Rc::new(literal.clone())),
_ => panic!(""), },
767 => match &mut state.values[0] {
ref mut literal @ Token::False => Token::Lit(Rc::new(literal.clone())),
_ => panic!(""), },
768 => match &mut state.values[0] {
ref mut literal @ Token::Str(_) => Token::Lit(Rc::new(literal.clone())),
_ => panic!(""), },
769 => match &mut state.values[0] {
Token::LitStr(ref string) => Token::Str(string.clone()),
_ => panic!(""), },
770 => match &mut state.values[0] {
Token::LitStrRaw => Token::Str(String::from("FIXME RAW")),
_ => panic!(""), },
771 => match &mut state.values[0] {
Token::LitByteStr => Token::Str(String::from("FIXME BSTR")),
_ => panic!(""), },
772 => match &mut state.values[0] {
Token::LitByteStrRaw => Token::Str(String::from("FIXME BRAW")),
_ => panic!(""), },
773 => { (); Token::MaybeIdent },
774 => match &mut state.values[0] {
Token::Ident(_) => { (); Token::MaybeIdent },
_ => panic!(""), },
775 => match &mut state.values[0] {
Token::LiteralIdent(ref s) => Token::Ident(s.clone()),
_ => panic!(""), },
776 => match &mut state.values[0] {
Token::Catch => Token::Ident(String::from("catch")),
_ => panic!(""), },
777 => match &mut state.values[0] {
Token::DEFAULT => Token::Ident(String::from("default")),
_ => panic!(""), },
778 => match &mut state.values[0] {
Token::Union => Token::Ident(String::from("union")),
_ => panic!(""), },
779 => match &mut state.values[0] {
ref mut symbol @ Token::NoSpace => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
780 => match &mut state.values[0] {
ref mut symbol @ Token::LE => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
781 => match &mut state.values[0] {
ref mut symbol @ Token::EqualEqual => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
782 => match &mut state.values[0] {
ref mut symbol @ Token::NE => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
783 => match &mut state.values[0] {
ref mut symbol @ Token::GE => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
784 => match &mut state.values[0] {
ref mut symbol @ Token::AndAnd => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
785 => match &mut state.values[0] {
ref mut symbol @ Token::OrOr => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
786 => match &mut state.values[0] {
ref mut symbol @ Token::LArrow => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
787 => match &mut state.values[0] {
ref mut symbol @ Token::MinusEqual => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
788 => match &mut state.values[0] {
ref mut symbol @ Token::AndEqual => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
789 => match &mut state.values[0] {
ref mut symbol @ Token::OrEqual => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
790 => match &mut state.values[0] {
ref mut symbol @ Token::PlusEqual => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
791 => match &mut state.values[0] {
ref mut symbol @ Token::StarEqual => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
792 => match &mut state.values[0] {
ref mut symbol @ Token::SlashEqual => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
793 => match &mut state.values[0] {
ref mut symbol @ Token::CaretEqual => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
794 => match &mut state.values[0] {
ref mut symbol @ Token::PercentEqual => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
795 => match &mut state.values[0] {
ref mut symbol @ Token::DotDot => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
796 => match &mut state.values[0] {
ref mut symbol @ Token::DotDotDot => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
797 => match &mut state.values[0] {
ref mut symbol @ Token::ModSep => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
798 => match &mut state.values[0] {
ref mut symbol @ Token::RArrow => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
799 => match &mut state.values[0] {
ref mut symbol @ Token::FatArrow => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
800 => match &mut state.values[0] {
ref mut symbol @ Token::LitByte => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
801 => match &mut state.values[0] {
ref mut symbol @ Token::LitChar(_) => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
802 => match &mut state.values[0] {
ref mut symbol @ Token::LitInteger(_) => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
803 => match &mut state.values[0] {
ref mut symbol @ Token::LitFloat => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
804 => match &mut state.values[0] {
ref mut symbol @ Token::LitStr(_) => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
805 => match &mut state.values[0] {
ref mut symbol @ Token::LitStrRaw => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
806 => match &mut state.values[0] {
ref mut symbol @ Token::LitByteStr => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
807 => match &mut state.values[0] {
ref mut symbol @ Token::LitByteStrRaw => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
808 => match &mut state.values[0] {
ref mut symbol @ Token::LiteralIdent(_) => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
809 => match &mut state.values[0] {
ref mut symbol @ Token::Underscore => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
810 => match &mut state.values[0] {
ref mut symbol @ Token::LiteralLifetime(_) => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
811 => match &mut state.values[0] {
ref mut symbol @ Token::LittleSelf => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
812 => match &mut state.values[0] {
ref mut symbol @ Token::Static => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
813 => match &mut state.values[0] {
ref mut symbol @ Token::As => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
814 => match &mut state.values[0] {
ref mut symbol @ Token::Break => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
815 => match &mut state.values[0] {
ref mut symbol @ Token::Catch => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
816 => match &mut state.values[0] {
ref mut symbol @ Token::Crate => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
817 => match &mut state.values[0] {
ref mut symbol @ Token::DEFAULT => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
818 => match &mut state.values[0] {
ref mut symbol @ Token::Else => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
819 => match &mut state.values[0] {
ref mut symbol @ Token::Enum => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
820 => match &mut state.values[0] {
ref mut symbol @ Token::Extern => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
821 => match &mut state.values[0] {
ref mut symbol @ Token::False => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
822 => match &mut state.values[0] {
ref mut symbol @ Token::FN => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
823 => match &mut state.values[0] {
ref mut symbol @ Token::For => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
824 => match &mut state.values[0] {
ref mut symbol @ Token::If => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
825 => match &mut state.values[0] {
ref mut symbol @ Token::Impl => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
826 => match &mut state.values[0] {
ref mut symbol @ Token::In => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
827 => match &mut state.values[0] {
ref mut symbol @ Token::LiteralLet => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
828 => match &mut state.values[0] {
ref mut symbol @ Token::Loop => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
829 => match &mut state.values[0] {
ref mut symbol @ Token::Match => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
830 => match &mut state.values[0] {
ref mut symbol @ Token::Mod => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
831 => match &mut state.values[0] {
ref mut symbol @ Token::Move => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
832 => match &mut state.values[0] {
ref mut symbol @ Token::Mut => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
833 => match &mut state.values[0] {
ref mut symbol @ Token::Pub => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
834 => match &mut state.values[0] {
ref mut symbol @ Token::Ref => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
835 => match &mut state.values[0] {
ref mut symbol @ Token::Return => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
836 => match &mut state.values[0] {
ref mut symbol @ Token::Struct => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
837 => match &mut state.values[0] {
ref mut symbol @ Token::Super => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
838 => match &mut state.values[0] {
ref mut symbol @ Token::True => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
839 => match &mut state.values[0] {
ref mut symbol @ Token::Trait => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
840 => match &mut state.values[0] {
ref mut symbol @ Token::Type => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
841 => match &mut state.values[0] {
ref mut symbol @ Token::Union => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
842 => match &mut state.values[0] {
ref mut symbol @ Token::Unsafe => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
843 => match &mut state.values[0] {
ref mut symbol @ Token::Use => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
844 => match &mut state.values[0] {
ref mut symbol @ Token::While => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
845 => match &mut state.values[0] {
ref mut symbol @ Token::Yield => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
846 => match &mut state.values[0] {
ref mut symbol @ Token::Continue => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
847 => match &mut state.values[0] {
ref mut symbol @ Token::BOX => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
848 => match &mut state.values[0] {
ref mut symbol @ Token::Const => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
849 => match &mut state.values[0] {
ref mut symbol @ Token::Where => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
850 => match &mut state.values[0] {
ref mut symbol @ Token::Typeof => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
851 => match &mut state.values[0] {
ref mut symbol @ Token::InnerDocComment => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
852 => match &mut state.values[0] {
ref mut symbol @ Token::OuterDocComment(_) => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
853 => match &mut state.values[0] {
ref mut symbol @ Token::Shebang => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
854 => match &mut state.values[0] {
ref mut symbol @ Token::StaticLifetime => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
855 => match &mut state.values[0] {
ref mut symbol @ Token::Semicolon => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
856 => match &mut state.values[0] {
ref mut symbol @ Token::Comma => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
857 => match &mut state.values[0] {
ref mut symbol @ Token::Dot => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
858 => match &mut state.values[0] {
ref mut symbol @ Token::At => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
859 => match &mut state.values[0] {
ref mut symbol @ Token::NumberSign => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
860 => match &mut state.values[0] {
ref mut symbol @ Token::Colon => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
861 => match &mut state.values[0] {
ref mut symbol @ Token::Equal => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
862 => match &mut state.values[0] {
ref mut symbol @ Token::QuestionMark => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
863 => match &mut state.values[0] {
ref mut symbol @ Token::Bang => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
864 => match &mut state.values[0] {
ref mut symbol @ Token::LT => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
865 => match &mut state.values[0] {
ref mut symbol @ Token::GT => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
866 => match &mut state.values[0] {
ref mut symbol @ Token::Minus => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
867 => match &mut state.values[0] {
ref mut symbol @ Token::Ampersand => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
868 => match &mut state.values[0] {
ref mut symbol @ Token::Vertical => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
869 => match &mut state.values[0] {
ref mut symbol @ Token::Plus => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
870 => match &mut state.values[0] {
ref mut symbol @ Token::Star => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
871 => match &mut state.values[0] {
ref mut symbol @ Token::Slash => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
872 => match &mut state.values[0] {
ref mut symbol @ Token::Caret => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
873 => match &mut state.values[0] {
ref mut symbol @ Token::Percent => Token::UnpairedToken(Rc::new(symbol.clone())),
_ => panic!(""), },
874 => Token::TokenTrees(vec![]),
875 => match &mut state.values[0..2] {
&mut [Token::TokenTrees(ref trees),Token::TokenTree(ref token)] => Token::TokenTrees({let mut new=(trees.clone());
new.push(token.clone()); new}),
_ => panic!(""), },
876 => match &mut state.values[0] {
Token::DelimitedTokenTrees(ref trees) => Token::TokenTree(trees.clone()),
_ => panic!(""), },
877 => match &mut state.values[0] {
Token::UnpairedToken(ref token) => Token::TokenTree(token.clone()),
_ => panic!(""), },
878 => match &mut state.values[0] {
Token::ParensDelimitedTokenTrees(ref trees) => Token::DelimitedTokenTrees(Rc::new(Token::ParensDelimitedTokenTrees(trees.clone()))),
_ => panic!(""), },
879 => match &mut state.values[0] {
Token::BracesDelimitedTokenTrees(ref trees) => Token::DelimitedTokenTrees(Rc::new(Token::BracesDelimitedTokenTrees(trees.clone()))),
_ => panic!(""), },
880 => match &mut state.values[0] {
Token::BracketsDelimitedTokenTrees(ref trees) => Token::DelimitedTokenTrees(Rc::new(Token::BracketsDelimitedTokenTrees(trees.clone()))),
_ => panic!(""), },
881 => match &mut state.values[0..3] {
&mut [Token::LPar,Token::TokenTrees(ref trees),Token::RPar] => Token::ParensDelimitedTokenTrees(trees.clone()),
_ => panic!(""), },
882 => match &mut state.values[0..3] {
&mut [Token::LBrace,Token::TokenTrees(ref trees),Token::RBrace] => Token::BracesDelimitedTokenTrees(trees.clone()),
_ => panic!(""), },
883 => match &mut state.values[0..3] {
&mut [Token::LBracket,Token::TokenTrees(ref trees),Token::RBracket] => Token::BracketsDelimitedTokenTrees(trees.clone()),
_ => panic!(""), },
884 => match &mut state.values[0] {
Token::NoSpace => { (); Token::MaybeSpace },
_ => panic!(""), },
885 => { (); Token::MaybeSpace },
886 => match &mut state.values[0..5] {
&mut [Token::Terminal,Token::Ident(ref id),Token::LBrace,Token::MaybeTerminalItems(ref items),Token::RBrace] => Token::ItemTerminal(ItemKind::Terminal(id.clone(),None,items.clone())),
_ => panic!(""), },
887 => match &mut state.values[0..8] {
&mut [Token::Terminal,Token::Ident(ref id),Token::LPar,ref mut sums @ Token::MaybeTySums(_),Token::RPar,Token::LBrace,Token::MaybeTerminalItems(ref items),Token::RBrace] => Token::ItemTerminal(ItemKind::Terminal(id.clone(),Some(Rc::new(sums.clone())),items.clone())),
_ => panic!(""), },
888 => match &mut state.values[0] {
Token::TerminalItems(ref items) => Token::MaybeTerminalItems(items.clone()),
_ => panic!(""), },
889 => Token::MaybeTerminalItems(vec![]),
890 => match &mut state.values[0] {
Token::TerminalItem(ref item) => Token::TerminalItems(vec![item . clone ()]),
_ => panic!(""), },
891 => match &mut state.values[0..2] {
&mut [Token::TerminalItem(ref item),Token::TerminalItems(ref items)] => Token::TerminalItems({let mut new=(vec![item . clone ()]);
new.extend(items.iter().map(|x|(x.clone()))); new}),
_ => panic!(""), },
892 => match &mut state.values[0] {
Token::ItemFn(ref item) => Token::TerminalItem(item.clone()),
_ => panic!(""), },
893 => match &mut state.values[0..5] {
&mut [Token::Nonterminal,Token::Ident(ref id),Token::LBrace,Token::MatchClauses(ref clauses),Token::RBrace] => Token::ItemNonterminal(ItemKind::Nonterminal(id.clone(),None,clauses.clone())),
_ => panic!(""), },
894 => match &mut state.values[0..8] {
&mut [Token::Nonterminal,Token::Ident(ref id),Token::LPar,ref mut sums @ Token::MaybeTySums(_),Token::RPar,Token::LBrace,Token::MatchClauses(ref clauses),Token::RBrace] => Token::ItemNonterminal(ItemKind::Nonterminal(id.clone(),Some(Rc::new(sums.clone())),clauses.clone())),
_ => panic!(""), },
_ => panic!(""), }) }//compute_value
fn table_terminal(token_index:usize)->bool { match token_index {
1|2|3|4|5|6|7|8|9|10|11|12|13|14|15|16|17|18|19|20|21|22|23|24|25|26|27|28|29|30|31|32|33|34|35|36|37|38|39|40|41|42|43|44|45|46|47|48|49|50|51|52|53|54|55|56|57|58|59|60|61|62|63|64|65|66|67|68|69|70|71|72|73|74|75|76|77|78|79|80|81|82|83|84|85|86|87|88|89|90|91|92|93|94|95|96|97|98|99|100|101|102|103|104 => true,
0|105|106|107|108|109|110|111|112|113|114|115|116|117|118|119|120|121|122|123|124|125|126|127|128|129|130|131|132|133|134|135|136|137|138|139|140|141|142|143|144|145|146|147|148|149|150|151|152|153|154|155|156|157|158|159|160|161|162|163|164|165|166|167|168|169|170|171|172|173|174|175|176|177|178|179|180|181|182|183|184|185|186|187|188|189|190|191|192|193|194|195|196|197|198|199|200|201|202|203|204|205|206|207|208|209|210|211|212|213|214|215|216|217|218|219|220|221|222|223|224|225|226|227|228|229|230|231|232|233|234|235|236|237|238|239|240|241|242|243|244|245|246|247|248|249|250|251|252|253|254|255|256|257|258|259|260|261|262|263|264|265|266|267|268|269|270|271|272|273|274|275|276|277|278|279|280|281|282|283|284|285|286|287|288|289|290|291|292|293|294|295|296|297|298|299|300|301|302|303|304|305|306|307|308|309|310|311|312|313|314|315|316|317|318|319|320|321|322 => false,
_ => panic!("table_terminal"), } }//table_terminal
fn table_priority(a:usize, b:usize) -> Option<Ordering> { match (a,b) {
(492,492) => Some(Ordering::Equal),
(492,507) => Some(Ordering::Less),
(492,551) => Some(Ordering::Equal),
(492,566) => Some(Ordering::Less),
(492,611) => Some(Ordering::Equal),
(492,626) => Some(Ordering::Less),
(507,492) => Some(Ordering::Greater),
(507,507) => Some(Ordering::Equal),
(507,551) => Some(Ordering::Greater),
(507,566) => Some(Ordering::Equal),
(507,611) => Some(Ordering::Greater),
(507,626) => Some(Ordering::Equal),
(551,492) => Some(Ordering::Equal),
(551,507) => Some(Ordering::Less),
(551,551) => Some(Ordering::Equal),
(551,566) => Some(Ordering::Less),
(551,611) => Some(Ordering::Equal),
(551,626) => Some(Ordering::Less),
(566,492) => Some(Ordering::Greater),
(566,507) => Some(Ordering::Equal),
(566,551) => Some(Ordering::Greater),
(566,566) => Some(Ordering::Equal),
(566,611) => Some(Ordering::Greater),
(566,626) => Some(Ordering::Equal),
(611,492) => Some(Ordering::Equal),
(611,507) => Some(Ordering::Less),
(611,551) => Some(Ordering::Equal),
(611,566) => Some(Ordering::Less),
(611,611) => Some(Ordering::Equal),
(611,626) => Some(Ordering::Less),
(626,492) => Some(Ordering::Greater),
(626,507) => Some(Ordering::Equal),
(626,551) => Some(Ordering::Greater),
(626,566) => Some(Ordering::Equal),
(626,611) => Some(Ordering::Greater),
(626,626) => Some(Ordering::Equal),
_ => None, } }//table_priority
fn table_associativity(rule:usize) -> Option<Associativity> { match rule {
_ => None, } }//table_associativity
fn to_usize(token:&Token) -> usize { match token { &Token::DummyStart => 0,
&Token::Static => 1,
&Token::Mut => 2,
&Token::Const => 3,
&Token::Crate => 4,
&Token::Extern => 5,
&Token::As => 6,
&Token::Struct => 7,
&Token::Enum => 8,
&Token::Union => 9,
&Token::Mod => 10,
&Token::Unsafe => 11,
&Token::FN => 12,
&Token::Pub => 13,
&Token::LittleSelf => 14,
&Token::Type => 15,
&Token::For => 16,
&Token::Trait => 17,
&Token::DEFAULT => 18,
&Token::Impl => 19,
&Token::Where => 20,
&Token::Super => 21,
&Token::BOX => 22,
&Token::Ref => 23,
&Token::Typeof => 24,
&Token::StaticLifetime => 25,
&Token::Continue => 26,
&Token::Return => 27,
&Token::Break => 28,
&Token::Yield => 29,
&Token::Move => 30,
&Token::Match => 31,
&Token::If => 32,
&Token::Else => 33,
&Token::LiteralLet => 34,
&Token::While => 35,
&Token::Loop => 36,
&Token::In => 37,
&Token::True => 38,
&Token::False => 39,
&Token::Catch => 40,
&Token::Use => 41,
&Token::Terminal => 42,
&Token::Nonterminal => 43,
&Token::ShebangLine => 44,
&Token::LitInteger(_) => 45,
&Token::LitByte => 46,
&Token::LitChar(_) => 47,
&Token::LiteralLifetime(_) => 48,
&Token::LitFloat => 49,
&Token::LitStr(_) => 50,
&Token::LitStrRaw => 51,
&Token::LitByteStr => 52,
&Token::LitByteStrRaw => 53,
&Token::NoSpace => 54,
&Token::InnerDocComment => 55,
&Token::OuterDocComment(_) => 56,
&Token::LiteralIdent(_) => 57,
&Token::Shebang => 58,
&Token::NumberSign => 59,
&Token::FatArrow => 60,
&Token::EqualEqual => 61,
&Token::NE => 62,
&Token::Equal => 63,
&Token::LArrow => 64,
&Token::RArrow => 65,
&Token::LE => 66,
&Token::GE => 67,
&Token::MinusEqual => 68,
&Token::AndEqual => 69,
&Token::OrEqual => 70,
&Token::PlusEqual => 71,
&Token::StarEqual => 72,
&Token::SlashEqual => 73,
&Token::CaretEqual => 74,
&Token::PercentEqual => 75,
&Token::GT => 76,
&Token::Underscore => 77,
&Token::OrOr => 78,
&Token::Vertical => 79,
&Token::Comma => 80,
&Token::AndAnd => 81,
&Token::Ampersand => 82,
&Token::DotDotDot => 83,
&Token::DotDot => 84,
&Token::Dot => 85,
&Token::ModSep => 86,
&Token::Colon => 87,
&Token::Caret => 88,
&Token::Percent => 89,
&Token::Semicolon => 90,
&Token::Bang => 91,
&Token::At => 92,
&Token::Star => 93,
&Token::QuestionMark => 94,
&Token::LBracket => 95,
&Token::RBracket => 96,
&Token::LPar => 97,
&Token::RPar => 98,
&Token::LBrace => 99,
&Token::RBrace => 100,
&Token::LT => 101,
&Token::Plus => 102,
&Token::Minus => 103,
&Token::Slash => 104,
&Token::WholeCrate(_) => 105,
&Token::MaybeShebang => 106,
&Token::MaybeInnerAttrs => 107,
&Token::InnerAttrs => 108,
&Token::InnerAttr => 109,
&Token::MaybeOuterAttrs(_) => 110,
&Token::OuterAttrs(_) => 111,
&Token::OuterAttr(_) => 112,
&Token::MetaItem(_) => 113,
&Token::MetaSeq(_) => 114,
&Token::MaybeModItems(_) => 115,
&Token::ModItems(_) => 116,
&Token::AttrsAndVis(_) => 117,
&Token::ModItem(_,_) => 118,
&Token::Item(_) => 119,
&Token::StmtItem(_) => 120,
&Token::ItemStatic => 121,
&Token::ItemConst => 122,
&Token::ItemMacro(_) => 123,
&Token::ViewItem(_) => 124,
&Token::ExternFnItem => 125,
&Token::UseItem(_) => 126,
&Token::ViewPath(_) => 127,
&Token::BlockItem(_) => 128,
&Token::MaybeTyAscription(_) => 129,
&Token::MaybeInitExpr(_) => 130,
&Token::ItemStruct(_) => 131,
&Token::StructDeclArgs(_) => 132,
&Token::StructTupleArgs => 133,
&Token::StructDeclFields(_) => 134,
&Token::StructDeclField(_,_) => 135,
&Token::StructTupleFields => 136,
&Token::StructTupleField => 137,
&Token::ItemEnum(_) => 138,
&Token::EnumDefs(_) => 139,
&Token::EnumDef(_,_) => 140,
&Token::EnumArgs(_) => 141,
&Token::ItemUnion => 142,
&Token::ItemMod => 143,
&Token::ItemForeignMod => 144,
&Token::MaybeAbi => 145,
&Token::MaybeForeignItems => 146,
&Token::ForeignItems => 147,
&Token::ForeignItem => 148,
&Token::ItemForeignStatic => 149,
&Token::ItemForeignFn => 150,
&Token::FnDeclAllowVariadic => 151,
&Token::FnParamsAllowVariadic => 152,
&Token::Visibility => 153,
&Token::IdentsOrSelf(_) => 154,
&Token::IdentOrSelf(_) => 155,
&Token::ItemType => 156,
&Token::ForSized => 157,
&Token::ItemTrait => 158,
&Token::MaybeTraitItems => 159,
&Token::TraitItems => 160,
&Token::TraitItem => 161,
&Token::TraitConst => 162,
&Token::MaybeConstDefault => 163,
&Token::TraitType => 164,
&Token::MaybeUnsafe => 165,
&Token::MaybeDefaultMaybeUnsafe => 166,
&Token::TraitMethod => 167,
&Token::TypeMethod => 168,
&Token::Method => 169,
&Token::ImplMethod(_) => 170,
&Token::ItemImpl(_) => 171,
&Token::MaybeImplItems(_) => 172,
&Token::ImplItems(_) => 173,
&Token::ImplItem(_) => 174,
&Token::MaybeDefault => 175,
&Token::ImplConst => 176,
&Token::ImplType => 177,
&Token::ItemFn(_) => 178,
&Token::ItemUnsafeFn => 179,
&Token::FnDecl(_,_) => 180,
&Token::FnDeclWithSelf(_,_,_,_,_,_) => 181,
&Token::FnDeclWithSelfAllowAnonParams => 182,
&Token::FnParams(_) => 183,
&Token::FnAnonParams => 184,
&Token::FnParamsWithSelf(_,_,_,_,_) => 185,
&Token::FnAnonParamsWithSelf => 186,
&Token::MaybeParams(_) => 187,
&Token::Params(_) => 188,
&Token::Param(_,_) => 189,
&Token::InferrableParams(_) => 190,
&Token::InferrableParam(_,_) => 191,
&Token::MaybeCommaParams(_) => 192,
&Token::MaybeCommaAnonParams => 193,
&Token::MaybeAnonParams => 194,
&Token::AnonParams => 195,
&Token::AnonParam => 196,
&Token::AnonParamsAllowVariadicTail => 197,
&Token::NamedArg => 198,
&Token::RetTy(_) => 199,
&Token::GenericParams(_,_) => 200,
&Token::MaybeWhereClause => 201,
&Token::WhereClause => 202,
&Token::WherePredicates => 203,
&Token::WherePredicate => 204,
&Token::MaybeForLifetimes => 205,
&Token::TyParams(_) => 206,
&Token::PathNoTypesAllowed(_) => 207,
&Token::PathGenericArgsWithoutColons(_) => 208,
&Token::GenericArgs(_) => 209,
&Token::GenericValues(_) => 210,
&Token::MaybeTySumsAndOrBindings(_) => 211,
&Token::MaybeBindings => 212,
&Token::Pat(_) => 213,
&Token::PatsOr(_) => 214,
&Token::BindingMode(_) => 215,
&Token::LitOrPath(_) => 216,
&Token::PatField => 217,
&Token::PatFields => 218,
&Token::PatStruct => 219,
&Token::PatTup(_) => 220,
&Token::PatTupElts(_) => 221,
&Token::PatVec => 222,
&Token::PatVecElts => 223,
&Token::Ty(_) => 224,
&Token::TyPrim(_) => 225,
&Token::TyBareFn => 226,
&Token::TyFnDecl => 227,
&Token::TyClosure => 228,
&Token::ForInType => 229,
&Token::ForInTypeSuffix => 230,
&Token::MaybeMut(_) => 231,
&Token::MaybeMutOrConst => 232,
&Token::TyQualifiedPathAndGenericValues => 233,
&Token::TyQualifiedPath => 234,
&Token::MaybeTySums(_) => 235,
&Token::TySums(_) => 236,
&Token::TySum(_) => 237,
&Token::TySumElt(_) => 238,
&Token::TyPrimSum(_) => 239,
&Token::TyPrimSumElt(_) => 240,
&Token::MaybeTyParamBounds => 241,
&Token::TyParamBounds => 242,
&Token::Boundseq => 243,
&Token::Polybound => 244,
&Token::Bindings => 245,
&Token::Binding => 246,
&Token::TyParam(_) => 247,
&Token::MaybeBounds => 248,
&Token::Bounds => 249,
&Token::Bound => 250,
&Token::MaybeLTBounds => 251,
&Token::LTBounds => 252,
&Token::MaybeTyDefault => 253,
&Token::MaybeLifetimes => 254,
&Token::Lifetimes(_) => 255,
&Token::LifetimeAndBounds(_) => 256,
&Token::Lifetime(_) => 257,
&Token::TraitRef(_) => 258,
&Token::InnerAttrsAndBlock(_,_) => 259,
&Token::Block(_,_) => 260,
&Token::MaybeStmts(_,_) => 261,
&Token::Stmts(_) => 262,
&Token::Stmt(_) => 263,
&Token::MaybeExprs(_) => 264,
&Token::MaybeExpr(_) => 265,
&Token::Exprs(_) => 266,
&Token::PathExpr(_) => 267,
&Token::PathGenericArgsWithColons(_) => 268,
&Token::MacroExpr(_,_,_) => 269,
&Token::NonblockExpr(_) => 270,
&Token::Expr(_) => 271,
&Token::ExprNostruct(_) => 272,
&Token::NonblockPrefixExprNostruct(_) => 273,
&Token::NonblockPrefixExpr(_) => 274,
&Token::ExprQualifiedPath => 275,
&Token::MaybeQPathParams => 276,
&Token::MaybeAsTraitRef => 277,
&Token::LambdaExpr(_) => 278,
&Token::LambdaExprNoFirstBar(_) => 279,
&Token::LambdaExprNostruct(_) => 280,
&Token::LambdaExprNostructNoFirstBar(_) => 281,
&Token::VecExpr => 282,
&Token::StructExprFields(_) => 283,
&Token::MaybeFieldInits(_) => 284,
&Token::FieldInits(_) => 285,
&Token::FieldInit(_,_) => 286,
&Token::DefaultFieldInit => 287,
&Token::BlockExpr(_) => 288,
&Token::FullBlockExpr(_) => 289,
&Token::BlockExprDot => 290,
&Token::ExprMatch(_,_) => 291,
&Token::MatchClauses(_) => 292,
&Token::MatchClause(_,_,_) => 293,
&Token::NonblockMatchClause(_,_,_) => 294,
&Token::BlockMatchClause(_,_,_) => 295,
&Token::MaybeGuard => 296,
&Token::ExprIf(_,_,_) => 297,
&Token::ExprIfLet(_,_,_,_) => 298,
&Token::BlockOrIf(_) => 299,
&Token::ExprWhile(_,_) => 300,
&Token::ExprWhileLet => 301,
&Token::ExprLoop(_) => 302,
&Token::ExprFor(_,_,_) => 303,
&Token::MaybeLabel => 304,
&Token::Let(_) => 305,
&Token::Lit(_) => 306,
&Token::Str(_) => 307,
&Token::MaybeIdent => 308,
&Token::Ident(_) => 309,
&Token::UnpairedToken(_) => 310,
&Token::TokenTrees(_) => 311,
&Token::TokenTree(_) => 312,
&Token::DelimitedTokenTrees(_) => 313,
&Token::ParensDelimitedTokenTrees(_) => 314,
&Token::BracesDelimitedTokenTrees(_) => 315,
&Token::BracketsDelimitedTokenTrees(_) => 316,
&Token::MaybeSpace => 317,
&Token::ItemTerminal(_) => 318,
&Token::MaybeTerminalItems(_) => 319,
&Token::TerminalItems(_) => 320,
&Token::TerminalItem(_) => 321,
&Token::ItemNonterminal(_) => 322,
} }//to_usize
}//impl
