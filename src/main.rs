#[derive(Debug)]
struct Account {
    id: u32,
    balance: i32,
    holder: String,
}

#[derive(Debug)]
struct Bank {
    accounts: Vec<Account>,
}

// Inherited Implementation for Bank
impl Bank {
    // Associate Function
    fn new() -> Self {
        Bank { accounts: vec![] }
    }

    // Methods
    fn add_account(&mut self, account: Account) {
        self.accounts.push(account);
    }

    fn total_balance(&self) -> i32 {
        self.accounts.iter().map(|account| account.balance).sum()
    }

    fn summary(&self) -> Vec<String> {
        self.accounts
            .iter()
            .map(|account| account.summary())
            .collect::<Vec<String>>()
    }
}

// Inherited Implementation for Account
impl Account {
    // Associated Function
    fn new(id: u32, holder: String) -> Self {
        Account {
            id,
            balance: 0,
            holder,
        }
    }

    // Methods
    fn deposit(&mut self, amount: i32) -> i32 {
        self.balance += amount;
        self.balance
    }

    fn withdraw(&mut self, amount: i32) -> i32 {
        self.balance -= amount;
        self.balance
    }

    fn summary(&self) -> String {
        format!("{} has a balance {}", self.holder, self.balance)
    }
}

// Helper Function
fn print_account(account: &Account) {
    println!("{:#?}", account);
}

fn main() {
    let mut bank = Bank::new();

    let mut account = Account::new(1, "Mahendra".to_string());
    account.deposit(500);
    account.withdraw(250);
    println!("{}", account.summary());

    bank.add_account(account);

    let mut account2 = Account::new(2, "Singamsetty".to_string());
    account2.deposit(500);
    bank.add_account(account2);

    println!("{:#?}", bank);
    println!("{:#?}", bank.summary());
    println!("{}", bank.total_balance());
}
