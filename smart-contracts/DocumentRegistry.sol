// SPDX-License-Identifier: MIT
pragma solidity ^0.8.0;

contract DocumentRegistry {
    enum DocumentStatus { SUBMITTED, REVIEWED, APPROVED, REJECTED }

    struct DocumentRecord {
        string cid;
        string documentId;
        string userId;
        uint256 timestamp;
        string fileName;
        uint256 fileSize;
        bool exists;
        DocumentStatus status;
        string reviewedBy;
        uint256 reviewedAt;
        string approvedBy;
        uint256 approvedAt;
    }
    
    mapping(string => DocumentRecord) private documents;
    mapping(address => uint256) public documentCount;
    
    event DocumentRegistered(
        string indexed documentId,
        string cid,
        string userId,
        uint256 timestamp
    );

    event DocumentStatusUpdated(
        string indexed documentId,
        DocumentStatus status,
        string updatedBy,
        uint256 timestamp
    );
    
    function registerDocument(
        string memory documentId,
        string memory cid,
        string memory userId,
        string memory fileName,
        uint256 fileSize
    ) public returns (bool) {
        require(!documents[documentId].exists, "Document already registered");
        
        documents[documentId] = DocumentRecord({
            cid: cid,
            documentId: documentId,
            userId: userId,
            timestamp: block.timestamp,
            fileName: fileName,
            fileSize: fileSize,
            exists: true,
            status: DocumentStatus.SUBMITTED,
            reviewedBy: "",
            reviewedAt: 0,
            approvedBy: "",
            approvedAt: 0
        });
        
        documentCount[msg.sender]++;
        
        emit DocumentRegistered(documentId, cid, userId, block.timestamp);
        
        return true;
    }

    function updateStatus(
        string memory documentId,
        DocumentStatus newStatus,
        string memory userId
    ) public returns (bool) {
        require(documents[documentId].exists, "Document not found");
        DocumentRecord storage doc = documents[documentId];

        if (newStatus == DocumentStatus.REVIEWED) {
            require(doc.status == DocumentStatus.SUBMITTED, "Invalid status transition");
            doc.reviewedBy = userId;
            doc.reviewedAt = block.timestamp;
        } else if (newStatus == DocumentStatus.APPROVED || newStatus == DocumentStatus.REJECTED) {
            require(doc.status == DocumentStatus.REVIEWED, "Invalid status transition");
            doc.approvedBy = userId;
            doc.approvedAt = block.timestamp;
        } else {
            revert("Invalid status");
        }

        doc.status = newStatus;
        emit DocumentStatusUpdated(documentId, newStatus, userId, block.timestamp);
        return true;
    }
    
    function getDocument(string memory documentId) 
        public 
        view 
        returns (
            string memory cid,
            string memory userId,
            uint256 timestamp,
            string memory fileName,
            uint256 fileSize,
            DocumentStatus status,
            string memory reviewedBy,
            uint256 reviewedAt,
            string memory approvedBy,
            uint256 approvedAt
        ) 
    {
        require(documents[documentId].exists, "Document not found");
        DocumentRecord memory doc = documents[documentId];
        return (
            doc.cid, 
            doc.userId, 
            doc.timestamp, 
            doc.fileName, 
            doc.fileSize,
            doc.status,
            doc.reviewedBy,
            doc.reviewedAt,
            doc.approvedBy,
            doc.approvedAt
        );
    }
    
    function verifyCID(string memory documentId, string memory cid) 
        public 
        view 
        returns (bool) 
    {
        require(documents[documentId].exists, "Document not found");
        return keccak256(bytes(documents[documentId].cid)) == keccak256(bytes(cid));
    }
}
