-- Aguarda o SQL Server estar pronto
WAITFOR DELAY '00:00:10';

-- Cria o banco de dados de teste
IF NOT EXISTS (SELECT name FROM sys.databases WHERE name = 'TestDB')
BEGIN
    CREATE DATABASE TestDB;
END
GO

USE TestDB;
GO

-- Cria schemas
IF NOT EXISTS (SELECT * FROM sys.schemas WHERE name = 'HR')
    EXEC('CREATE SCHEMA HR');
GO

IF NOT EXISTS (SELECT * FROM sys.schemas WHERE name = 'Sales')
    EXEC('CREATE SCHEMA Sales');
GO

IF NOT EXISTS (SELECT * FROM sys.schemas WHERE name = 'Inventory')
    EXEC('CREATE SCHEMA Inventory');
GO

-- Schema HR: Tabelas de RH
CREATE TABLE HR.Departments (
    DepartmentID INT IDENTITY(1,1) PRIMARY KEY,
    DepartmentName NVARCHAR(100) NOT NULL,
    ManagerID INT NULL,
    Budget DECIMAL(15,2) DEFAULT 0,
    CreatedDate DATETIME2 DEFAULT GETDATE(),
    IsActive BIT DEFAULT 1
);

CREATE TABLE HR.Employees (
    EmployeeID INT IDENTITY(1,1) PRIMARY KEY,
    FirstName NVARCHAR(50) NOT NULL,
    LastName NVARCHAR(50) NOT NULL,
    Email NVARCHAR(100) UNIQUE NOT NULL,
    Phone VARCHAR(20),
    HireDate DATE NOT NULL,
    Salary DECIMAL(10,2) NOT NULL,
    DepartmentID INT NOT NULL,
    ManagerID INT NULL,
    IsActive BIT DEFAULT 1,
    CONSTRAINT FK_Employees_Department FOREIGN KEY (DepartmentID) 
        REFERENCES HR.Departments(DepartmentID),
    CONSTRAINT FK_Employees_Manager FOREIGN KEY (ManagerID) 
        REFERENCES HR.Employees(EmployeeID)
);

CREATE TABLE HR.JobHistory (
    JobHistoryID INT IDENTITY(1,1) PRIMARY KEY,
    EmployeeID INT NOT NULL,
    DepartmentID INT NOT NULL,
    JobTitle NVARCHAR(100) NOT NULL,
    StartDate DATE NOT NULL,
    EndDate DATE NULL,
    Salary DECIMAL(10,2) NOT NULL,
    CONSTRAINT FK_JobHistory_Employee FOREIGN KEY (EmployeeID) 
        REFERENCES HR.Employees(EmployeeID) ON DELETE CASCADE,
    CONSTRAINT FK_JobHistory_Department FOREIGN KEY (DepartmentID) 
        REFERENCES HR.Departments(DepartmentID)
);

-- Schema Sales: Tabelas de Vendas
CREATE TABLE Sales.Customers (
    CustomerID INT IDENTITY(1,1) PRIMARY KEY,
    CompanyName NVARCHAR(100) NOT NULL,
    ContactName NVARCHAR(100),
    ContactEmail NVARCHAR(100),
    Phone VARCHAR(20),
    Address NVARCHAR(200),
    City NVARCHAR(50),
    State CHAR(2),
    PostalCode VARCHAR(10),
    Country NVARCHAR(50) DEFAULT 'USA',
    CreditLimit DECIMAL(10,2) DEFAULT 10000,
    CreatedDate DATETIME2 DEFAULT GETDATE()
);

CREATE TABLE Sales.Orders (
    OrderID INT IDENTITY(1,1) PRIMARY KEY,
    CustomerID INT NOT NULL,
    EmployeeID INT NOT NULL,
    OrderDate DATETIME2 DEFAULT GETDATE(),
    RequiredDate DATETIME2,
    ShippedDate DATETIME2 NULL,
    ShipAddress NVARCHAR(200),
    ShipCity NVARCHAR(50),
    ShipState CHAR(2),
    ShipPostalCode VARCHAR(10),
    TotalAmount DECIMAL(10,2) DEFAULT 0,
    OrderStatus VARCHAR(20) DEFAULT 'Pending',
    CONSTRAINT FK_Orders_Customer FOREIGN KEY (CustomerID) 
        REFERENCES Sales.Customers(CustomerID),
    CONSTRAINT FK_Orders_Employee FOREIGN KEY (EmployeeID) 
        REFERENCES HR.Employees(EmployeeID),
    CONSTRAINT CHK_OrderStatus CHECK (OrderStatus IN ('Pending', 'Processing', 'Shipped', 'Delivered', 'Cancelled'))
);

CREATE TABLE Sales.OrderDetails (
    OrderDetailID INT IDENTITY(1,1) PRIMARY KEY,
    OrderID INT NOT NULL,
    ProductID INT NOT NULL,
    Quantity INT NOT NULL DEFAULT 1,
    UnitPrice DECIMAL(10,2) NOT NULL,
    Discount DECIMAL(4,2) DEFAULT 0,
    LineTotal AS (Quantity * UnitPrice * (1 - Discount/100)) PERSISTED,
    CONSTRAINT FK_OrderDetails_Order FOREIGN KEY (OrderID) 
        REFERENCES Sales.Orders(OrderID) ON DELETE CASCADE
);

-- Schema Inventory: Tabelas de Inventário
CREATE TABLE Inventory.Categories (
    CategoryID INT IDENTITY(1,1) PRIMARY KEY,
    CategoryName NVARCHAR(50) NOT NULL UNIQUE,
    Description NVARCHAR(MAX),
    IsActive BIT DEFAULT 1
);

CREATE TABLE Inventory.Products (
    ProductID INT IDENTITY(1,1) PRIMARY KEY,
    ProductName NVARCHAR(100) NOT NULL,
    CategoryID INT NOT NULL,
    SupplierID INT,
    UnitPrice DECIMAL(10,2) NOT NULL,
    UnitsInStock INT DEFAULT 0,
    UnitsOnOrder INT DEFAULT 0,
    ReorderLevel INT DEFAULT 10,
    Discontinued BIT DEFAULT 0,
    SKU VARCHAR(50) UNIQUE,
    Weight DECIMAL(8,2),
    CONSTRAINT FK_Products_Category FOREIGN KEY (CategoryID) 
        REFERENCES Inventory.Categories(CategoryID),
    CONSTRAINT CHK_UnitPrice CHECK (UnitPrice >= 0),
    CONSTRAINT CHK_UnitsInStock CHECK (UnitsInStock >= 0)
);

CREATE TABLE Inventory.Suppliers (
    SupplierID INT IDENTITY(1,1) PRIMARY KEY,
    CompanyName NVARCHAR(100) NOT NULL,
    ContactName NVARCHAR(100),
    ContactTitle NVARCHAR(50),
    Phone VARCHAR(20),
    Email NVARCHAR(100),
    Address NVARCHAR(200),
    City NVARCHAR(50),
    State CHAR(2),
    PostalCode VARCHAR(10),
    Country NVARCHAR(50) DEFAULT 'USA',
    IsActive BIT DEFAULT 1
);

-- Adiciona FK de Supplier em Products
ALTER TABLE Inventory.Products
ADD CONSTRAINT FK_Products_Supplier FOREIGN KEY (SupplierID) 
    REFERENCES Inventory.Suppliers(SupplierID);

-- Adiciona FK em OrderDetails para Products
ALTER TABLE Sales.OrderDetails
ADD CONSTRAINT FK_OrderDetails_Product FOREIGN KEY (ProductID) 
    REFERENCES Inventory.Products(ProductID);

-- Cria índices para melhor performance
CREATE INDEX IX_Employees_DepartmentID ON HR.Employees(DepartmentID);
CREATE INDEX IX_Employees_Email ON HR.Employees(Email);
CREATE INDEX IX_Orders_CustomerID ON Sales.Orders(CustomerID);
CREATE INDEX IX_Orders_OrderDate ON Sales.Orders(OrderDate);
CREATE INDEX IX_OrderDetails_OrderID ON Sales.OrderDetails(OrderID);
CREATE INDEX IX_OrderDetails_ProductID ON Sales.OrderDetails(ProductID);
CREATE INDEX IX_Products_CategoryID ON Inventory.Products(CategoryID);
CREATE INDEX IX_Products_SKU ON Inventory.Products(SKU);

-- Cria índice único composto
CREATE UNIQUE INDEX UX_JobHistory_Employee_StartDate 
    ON HR.JobHistory(EmployeeID, StartDate);

-- Cria índice filtrado
CREATE INDEX IX_Products_Active 
    ON Inventory.Products(ProductName) 
    WHERE Discontinued = 0;

PRINT 'Database schema created successfully!';